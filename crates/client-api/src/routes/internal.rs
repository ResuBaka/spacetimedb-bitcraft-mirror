use crate::{ControlStateDelegate, NodeDelegate};

#[cfg(not(target_env = "msvc"))]
mod jemalloc_profiling {
    use axum::body::Body;
    use axum::extract::Query;
    use axum::response::{IntoResponse, Response};
    use axum::Json;
    use http::header::CONTENT_TYPE;
    use http::StatusCode;
    use serde::{Deserialize, Serialize};

    /// Query parameters for the unified `heap` endpoint
    #[derive(Deserialize)]
    struct HeapQuery {
        format: Option<String>,
    }

    async fn handle_get_heap(Query(params): Query<HeapQuery>) -> Result<impl IntoResponse, (StatusCode, String)> {
        let Some(ctl) = jemalloc_pprof::PROF_CTL.as_ref() else {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "jemalloc profiling is disabled and cannot be activated".into(),
            ));
        };

        let mut prof_ctl = ctl.lock().await;
        require_profiling_activated(&prof_ctl)?;

        match params.format.as_deref() {
            Some("flame") => {
                let svg = prof_ctl
                    .dump_flamegraph()
                    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
                Response::builder()
                    .header(CONTENT_TYPE, "image/svg+xml")
                    .body(Body::from(svg))
                    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))
            }
            // Default to pprof if no or an invalid format is provided
            _ => {
                let pprof = prof_ctl
                    .dump_pprof()
                    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
                Response::builder()
                    .header(CONTENT_TYPE, "application/octet-stream")
                    .body(Body::from(pprof))
                    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))
            }
        }
    }

    /// Checks whether jemalloc profiling is activated an returns an error response if not.
    fn require_profiling_activated(prof_ctl: &jemalloc_pprof::JemallocProfCtl) -> Result<(), (StatusCode, String)> {
        if prof_ctl.activated() {
            Ok(())
        } else {
            Err((
                axum::http::StatusCode::FORBIDDEN,
                "heap profiling is not activate. Activate by POSTing to /heap/settings?enabled=true".into(),
            ))
        }
    }

    /// Query parameters for toggling heap profiling
    #[derive(Deserialize)]
    struct ToggleQuery {
        enabled: bool,
    }

    /// JSON response for the current state of heap profiling
    #[derive(Serialize)]
    struct CurrentState {
        enabled: bool,
    }

    /// Handles toggling heap profiling (on or off) via a `POST` request
    async fn handle_post_heap_enabled(
        Query(params): Query<ToggleQuery>,
    ) -> Result<impl IntoResponse, (StatusCode, String)> {
        let Some(ctl) = jemalloc_pprof::PROF_CTL.as_ref() else {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "jemalloc profiling is disabled and cannot be activated".into(),
            ));
        };

        let mut prof_ctl = ctl.lock().await;

        if params.enabled {
            prof_ctl.activate().map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to activate heap profiling: {e}"),
                )
            })?;
            Ok(("Heap profiling activated").into_response())
        } else {
            prof_ctl.deactivate().map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to deactivate heap profiling: {e}"),
                )
            })?;
            Ok(("Heap profiling deactivated").into_response())
        }
    }

    /// Handles retrieving the current state of heap profiling via a `GET` request
    async fn handle_get_heap_enabled() -> Result<impl IntoResponse, (StatusCode, String)> {
        let Some(ctl) = jemalloc_pprof::PROF_CTL.as_ref() else {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "jemalloc profiling is disabled and cannot be activated.".into(),
            ));
        };

        let prof_ctl = ctl.lock().await;

        let current_state = CurrentState {
            enabled: prof_ctl.activated(),
        };

        Ok(Json(current_state))
    }

    pub fn jemalloc_router<S: Clone + Send + Sync + 'static>() -> axum::Router<S> {
        use axum::routing::get;
        axum::Router::new()
            .route("/", get(handle_get_heap))
            .route("/settings", get(handle_get_heap_enabled).post(handle_post_heap_enabled))
    }
}

#[cfg(target_env = "msvc")]
mod jemalloc_profiling {
    use axum::response::IntoResponse;
    use http::StatusCode;

    async fn jemalloc_unsupported() -> impl IntoResponse {
        // Return an error for msvc environments
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "jemalloc heap profiling is not supported on this platform.",
        )
    }

    pub fn jemalloc_router<S: Clone + Send + Sync + 'static>() -> axum::Router<S> {
        use axum::routing::get;
        axum::Router::new()
            .route("/", get(jemalloc_unsupported))
            .route("/settings", get(jemalloc_unsupported).post(jemalloc_unsupported))
    }
}

/// Per-query subscription evaluation counters, for finding the queries
/// that cost the most to keep up to date.
mod subscription_stats {
    use axum::extract::{Path, Query, State};
    use axum::response::IntoResponse;
    use axum::Json;
    use http::{HeaderMap, StatusCode};
    use serde::{Deserialize, Serialize};

    use crate::routes::database::find_module_and_database;
    use crate::util::NameOrIdentity;
    use crate::{ControlStateDelegate, NodeDelegate};

    #[derive(Deserialize)]
    pub struct QueriesParams {
        name_or_identity: NameOrIdentity,
    }

    #[derive(Deserialize)]
    pub struct QueriesQuery {
        /// `evals` (default), `time`, `misses` or `rows`.
        sort: Option<String>,
        /// How many queries to list; defaults to 50.
        limit: Option<usize>,
    }

    #[derive(Default, Serialize)]
    struct Totals {
        queries: usize,
        unrouted_queries: usize,
        v1_evals: u64,
        v2_evals: u64,
        /// v1-loop evaluations of queries that have no v1 subscriber.
        v1_evals_without_v1_subscribers: u64,
        matched: u64,
        rows: u64,
        eval_micros: u64,
    }

    /// `GET /internal/subscriptions/:name_or_identity/queries`
    ///
    /// The response contains other clients' SQL text,
    /// so requests that arrived through a reverse proxy are refused.
    pub async fn queries<S>(
        State(worker_ctx): State<S>,
        Path(QueriesParams { name_or_identity }): Path<QueriesParams>,
        Query(QueriesQuery { sort, limit }): Query<QueriesQuery>,
        headers: HeaderMap,
    ) -> axum::response::Result<impl IntoResponse>
    where
        S: ControlStateDelegate + NodeDelegate,
    {
        if headers.contains_key("x-forwarded-for") || headers.contains_key("x-real-ip") {
            return Err(StatusCode::NOT_FOUND.into());
        }

        let (module, _) = find_module_and_database(&worker_ctx, name_or_identity).await?;
        let mut queries = module.subscriptions().query_eval_stats();

        let mut totals = Totals {
            queries: queries.len(),
            ..Totals::default()
        };
        for q in &queries {
            totals.unrouted_queries += usize::from(!q.unrouted_table_ids.is_empty());
            totals.v1_evals += q.v1_evals;
            totals.v2_evals += q.v2_evals;
            if q.v1_subscribers == 0 {
                totals.v1_evals_without_v1_subscribers += q.v1_evals;
            }
            totals.matched += q.matched;
            totals.rows += q.rows;
            totals.eval_micros += q.eval_micros;
        }

        match sort.as_deref() {
            Some("time") => queries.sort_unstable_by_key(|q| std::cmp::Reverse(q.eval_micros)),
            Some("misses") => {
                queries.sort_unstable_by_key(|q| std::cmp::Reverse((q.v1_evals + q.v2_evals).saturating_sub(q.matched)))
            }
            Some("rows") => queries.sort_unstable_by_key(|q| std::cmp::Reverse(q.rows)),
            _ => queries.sort_unstable_by_key(|q| std::cmp::Reverse(q.v1_evals + q.v2_evals)),
        }
        queries.truncate(limit.unwrap_or(50));

        Ok(Json(serde_json::json!({ "totals": totals, "queries": queries })))
    }
}

// The internal router is for things that are not meant to be exposed to the public API.
pub fn router<S>() -> axum::Router<S>
where
    S: NodeDelegate + ControlStateDelegate + Clone + 'static,
{
    use axum::routing::get;
    axum::Router::new()
        .nest("/heap", jemalloc_profiling::jemalloc_router())
        .route(
            "/subscriptions/:name_or_identity/queries",
            get(subscription_stats::queries::<S>),
        )
}
