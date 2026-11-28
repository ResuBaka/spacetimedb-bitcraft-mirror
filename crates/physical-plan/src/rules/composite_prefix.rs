use super::and_expr;
use crate::plan::{IndexProbe, IxScan, Label, PhysicalExpr, PhysicalPlan};
use spacetimedb_lib::AlgebraicValue;
use spacetimedb_primitives::ColId;
use spacetimedb_schema::{
    def::IndexAlgorithm,
    schema::{IndexSchema, TableSchema},
};
use spacetimedb_sql_parser::ast::{BinOp, LogOp};
use std::ops::Bound;

fn literal(expr: &PhysicalExpr, label: Label, column: ColId) -> Option<(BinOp, &AlgebraicValue)> {
    let PhysicalExpr::BinOp(op, lhs, rhs) = expr else {
        return None;
    };
    let (PhysicalExpr::Field(field), PhysicalExpr::Value(value)) = (&**lhs, &**rhs) else {
        return None;
    };
    (field.label == label && field.field_pos == column.idx()).then_some((*op, value))
}

/// Construct complete, inclusive keys in declared index order. Integer suffixes
/// have real extrema accepted by both the typed byte-key and general indexes.
fn prefix_probe(
    schema: &TableSchema,
    index: &IndexSchema,
    label: Label,
    terms: &[PhysicalExpr],
) -> Option<(Vec<usize>, IndexProbe)> {
    let IndexAlgorithm::BTree(tree) = &index.index_algorithm else {
        return None;
    };
    if tree.columns.len() < 2 {
        return None;
    }
    let mut consumed = Vec::new();
    let mut low = Vec::new();
    let mut high = Vec::new();
    for (i, column) in tree.columns.iter().enumerate() {
        let ty = &schema.get_column(column.idx())?.col_type;
        if !ty.is_integer() {
            return None;
        }
        let next = i == consumed.len();
        if next
            && let Some((pos, value)) = terms.iter().enumerate().find_map(|(pos, term)| {
                let (BinOp::Eq, value) = literal(term, label, column)? else {
                    return None;
                };
                Some((pos, value))
            })
        {
            consumed.push(pos);
            low.push(value.clone());
            high.push(value.clone());
            continue;
        }
        if consumed.is_empty() {
            return None;
        }
        let mut lo = ty.min_value()?;
        let mut hi = ty.max_value()?;
        if next {
            // Keep inequalities as residuals. Including either endpoint is safe
            // even for strict comparisons and overlapping or duplicate bounds.
            for (op, value) in terms.iter().filter_map(|term| literal(term, label, column)) {
                match op {
                    BinOp::Gt | BinOp::Gte if *value > lo => lo = value.clone(),
                    BinOp::Lt | BinOp::Lte if *value < hi => hi = value.clone(),
                    _ => {}
                }
            }
            if lo > hi {
                return None;
            }
        }
        low.push(lo);
        high.push(hi);
    }
    if consumed.len() == low.len() {
        return None;
    }
    let bound = |parts: Vec<AlgebraicValue>| Bound::Included(PhysicalExpr::Value(AlgebraicValue::product(parts)));
    Some((consumed, IndexProbe::Range(bound(low), bound(high))))
}

/// Fallback after exact-key selection. Never substitute a partial hash lookup,
/// push a predicate through a LIMIT, or require building an index over a delta.
pub(crate) fn select_prefix_scan(plan: PhysicalPlan) -> PhysicalPlan {
    let PhysicalPlan::Filter(input, expr) = &plan else {
        return plan;
    };
    let PhysicalPlan::TableScan(scan, label) = &**input else {
        return plan;
    };
    if scan.delta.is_some() || scan.limit.is_some() {
        return plan;
    }
    let terms = match expr {
        PhysicalExpr::LogOp(LogOp::And, terms) => terms.as_slice(),
        term => std::slice::from_ref(term),
    };
    let Some((index_id, (consumed, probe))) = scan
        .schema
        .indexes
        .iter()
        .filter_map(|index| Some((index.index_id, prefix_probe(&scan.schema, index, *label, terms)?)))
        .max_by_key(|(_, (positions, _))| positions.len())
    else {
        return plan;
    };
    let indexed = PhysicalPlan::IxScan(
        IxScan {
            schema: scan.schema.clone(),
            limit: None,
            delta: None,
            index_id,
            probe,
        },
        *label,
    );
    let PhysicalPlan::Filter(_, PhysicalExpr::LogOp(LogOp::And, terms)) = plan else {
        return indexed;
    };
    let residual = terms
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !consumed.contains(i))
        .map(|(_, term)| term)
        .collect();
    match and_expr(residual) {
        Some(expr) => PhysicalPlan::Filter(Box::new(indexed), expr),
        None => indexed,
    }
}
