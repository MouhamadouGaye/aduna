// Query execution engine.

use std::cmp::Ordering;

use aduna_data_core::{DataObject, DataStore, Value};

use crate::{Operator, Query, QueryResult, SortDirection};

/// Executes queries against a data store.
pub struct QueryEngine;

impl QueryEngine {
    /// Executes a query and returns matching objects.
    #[must_use]
    pub fn execute<'a>(store: &'a DataStore, query: &Query) -> QueryResult<'a> {
        let mut objects: Vec<&DataObject> = store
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

                let matches_relations = query.relation_filters().iter().all(|filter| match filter
                    .direction()
                {
                    crate::RelationDirection::Outgoing => store.has_outgoing_relation(
                        object.id(),
                        filter.object_id(),
                        filter.relation_kind(),
                    ),

                    crate::RelationDirection::Incoming => store.has_incoming_relation(
                        filter.object_id(),
                        object.id(),
                        filter.relation_kind(),
                    ),
                });

                matches_fields && matches_relations
            })
            .collect();

        // Stable sorting preserves the original order when values compare equal.
        objects.sort_by(|left, right| {
            for clause in query.sorts() {
                let left_value = left.get(clause.field());
                let right_value = right.get(clause.field());

                let ordering = match (left_value, right_value) {
                    // Missing values always remain at the end.
                    (None, None) => Ordering::Equal,
                    (None, Some(_)) => return Ordering::Greater,
                    (Some(_), None) => return Ordering::Less,

                    (Some(left), Some(right)) => {
                        let ordering = compare_sort_values(left, right);

                        match clause.direction() {
                            SortDirection::Ascending => ordering,
                            SortDirection::Descending => ordering.reverse(),
                        }
                    }
                };

                if ordering != Ordering::Equal {
                    return ordering;
                }
            }

            Ordering::Equal
        });

        // Pagination is applied after filtering and sorting.
        let objects = objects.into_iter().skip(query.result_offset());

        let objects = match query.result_limit() {
            Some(limit) => objects.take(limit).collect(),
            None => objects.collect(),
        };

        QueryResult::new(objects)
    }
}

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

/// Compares values for sorting.
fn compare_sort_values(left: &Value, right: &Value) -> Ordering {
    match (left, right) {
        (Value::Integer(_) | Value::Float(_), Value::Integer(_) | Value::Float(_)) => {
            let left_is_nan = matches!(left, Value::Float(value) if value.is_nan());
            let right_is_nan = matches!(right, Value::Float(value) if value.is_nan());

            match (left_is_nan, right_is_nan) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => compare_numbers(left, right).unwrap_or(Ordering::Equal),
            }
        }

        (Value::Text(a), Value::Text(b)) => a.cmp(b),
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        (Value::Null, Value::Null) => Ordering::Equal,
        (Value::Bytes(a), Value::Bytes(b)) => a.cmp(b),

        _ => value_type_rank(left).cmp(&value_type_rank(right)),
    }
}

/// Returns a stable type rank for values of different types.
fn value_type_rank(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Boolean(_) => 1,
        Value::Integer(_) | Value::Float(_) => 2,
        Value::Text(_) => 3,
        Value::Bytes(_) => 4,
        Value::Array(_) => 5,
        Value::Map(_) => 6,
    }
}
