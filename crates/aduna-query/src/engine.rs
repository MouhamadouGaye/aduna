// engine.rs
//! Query execution engine.

use std::cmp::Ordering;

use aduna_data_core::{DataStore, Value};

use crate::{Operator, Query, QueryResult};

/// Executes queries against a data store.
pub struct QueryEngine;

impl QueryEngine {
    // /// Executes a query and returns matching objects.
    // #[must_use]
    // pub fn execute<'a>(store: &'a DataStore, query: &Query) -> QueryResult<'a> {
    //     let objects = store
    //         .iter_objects()
    //         .filter(|object| {
    //             query.filters().iter().all(|filter| {
    //                 let field_value = object.get(filter.field());

    //                 match filter.operator() {
    //                     Operator::Equals => field_value == filter.value(),
    //                     Operator::NotEquals => field_value != filter.value(),
    //                     Operator::Exists => field_value.is_some(),
    //                     Operator::NotExists => field_value.is_none(),
    //                     Operator::GreaterThan => {
    //                         matches!(
    //                             field_value.zip(filter.value()),
    //                             Some((left, right))
    //                                 if compare_numbers(left, right)
    //                                     == Some(Ordering::Greater)
    //                         )
    //                     }
    //                     Operator::GreaterThanOrEqual => {
    //                         matches!(
    //                             field_value.zip(filter.value()),
    //                             Some((left, right))
    //                                 if matches!(
    //                                     compare_numbers(left, right),
    //                                     Some(Ordering::Greater | Ordering::Equal)
    //                                 )
    //                         )
    //                     }
    //                     Operator::LessThan => {
    //                         matches!(
    //                             field_value.zip(filter.value()),
    //                             Some((left, right))
    //                                 if compare_numbers(left, right)
    //                                     == Some(Ordering::Less)
    //                         )
    //                     }
    //                     Operator::LessThanOrEqual => {
    //                         matches!(
    //                             field_value.zip(filter.value()),
    //                             Some((left, right))
    //                                 if matches!(
    //                                     compare_numbers(left, right),
    //                                     Some(Ordering::Less | Ordering::Equal)
    //                                 )
    //                         )
    //                     }
    //                 }
    //             })
    //         })
    //         .collect();

    //     QueryResult::new(objects)
    // }

    /// Executes a query and returns matching objects.
    #[must_use]
    pub fn execute<'a>(store: &'a DataStore, query: &Query) -> QueryResult<'a> {
        let objects = store
            .iter_objects()
            .filter(|object| {
                let matches_fields = query.filters().iter().all(|filter| {
                    let field_value = object.get(filter.field());

                    match filter.operator() {
                        Operator::Equals => field_value == filter.value(),
                        Operator::NotEquals => field_value != filter.value(),
                        Operator::Exists => field_value.is_some(),
                        Operator::NotExists => field_value.is_none(),
                        Operator::GreaterThan => {
                            matches!(
                                field_value.zip(filter.value()),
                                Some((left, right))
                                    if compare_numbers(left, right)
                                        == Some(Ordering::Greater)
                            )
                        }
                        Operator::GreaterThanOrEqual => {
                            matches!(
                                field_value.zip(filter.value()),
                                Some((left, right))
                                    if matches!(
                                        compare_numbers(left, right),
                                        Some(Ordering::Greater | Ordering::Equal)
                                    )
                            )
                        }
                        Operator::LessThan => {
                            matches!(
                                field_value.zip(filter.value()),
                                Some((left, right))
                                    if compare_numbers(left, right)
                                        == Some(Ordering::Less)
                            )
                        }
                        Operator::LessThanOrEqual => {
                            matches!(
                                field_value.zip(filter.value()),
                                Some((left, right))
                                    if matches!(
                                        compare_numbers(left, right),
                                        Some(Ordering::Less | Ordering::Equal)
                                    )
                            )
                        }
                    }
                });

                let matches_relations = query.relation_filters().iter().all(|filter| {
                    store.iter_relations().any(|relation| {
                        let direction_matches = match filter.direction() {
                            crate::RelationDirection::Outgoing => {
                                relation.source() == object.id()
                                    && relation.target() == filter.object_id()
                            }
                            crate::RelationDirection::Incoming => {
                                relation.target() == object.id()
                                    && relation.source() == filter.object_id()
                            }
                        };

                        let kind_matches = filter
                            .relation_kind()
                            .is_none_or(|kind| relation.kind() == kind);

                        direction_matches && kind_matches
                    })
                });

                matches_fields && matches_relations
            })
            .collect();

        QueryResult::new(objects)
    }
}

// /// Compares two numeric values.
// fn compare_numbers(left: &Value, right: &Value) -> Option<Ordering> {
//     match (left, right) {
//         (Value::Integer(a), Value::Integer(b)) => Some(a.cmp(b)),
//         (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
//         (Value::Integer(a), Value::Float(b)) => (*a as f64).partial_cmp(b),
//         (Value::Float(a), Value::Integer(b)) => a.partial_cmp(&(*b as f64)),
//         _ => None,
//     }
// }
/// Compares two numeric values without converting integers to floats.
fn compare_numbers(left: &Value, right: &Value) -> Option<Ordering> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Some(a.cmp(b)),
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),

        (Value::Integer(integer), Value::Float(float)) => compare_integer_float(*integer, *float),

        (Value::Float(float), Value::Integer(integer)) => {
            compare_integer_float(*integer, *float).map(Ordering::reverse)
        }

        _ => None,
    }
}

/// Compares an integer with a floating-point number.
fn compare_integer_float(integer: i64, float: f64) -> Option<Ordering> {
    if float.is_nan() {
        return None;
    }

    if float >= 9_223_372_036_854_775_808.0 {
        return Some(Ordering::Less);
    }

    if float < -9_223_372_036_854_775_808.0 {
        return Some(Ordering::Greater);
    }
    // Safe after checking that `float` is within the i64 range.
    #[allow(clippy::cast_possible_truncation)]
    let truncated = float.trunc() as i64;

    match integer.cmp(&truncated) {
        Ordering::Equal => {
            if float.fract() > 0.0 {
                Some(Ordering::Less)
            } else if float.fract() < 0.0 {
                Some(Ordering::Greater)
            } else {
                Some(Ordering::Equal)
            }
        }
        ordering => Some(ordering),
    }
}
