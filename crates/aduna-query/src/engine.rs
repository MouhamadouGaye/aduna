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

/// Compares values recursively for deterministic sorting.
///
/// Values are ordered by category, then by their contents.
/// Integers and floats share the same numeric category.
/// NaN values are considered equivalent and sort after other numbers.
fn compare_sort_values(left: &Value, right: &Value) -> Ordering {
    match (left, right) {
        (Value::Null, Value::Null) => Ordering::Equal,

        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),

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

        (Value::Bytes(a), Value::Bytes(b)) => a.cmp(b),

        (Value::Array(a), Value::Array(b)) => compare_arrays(a, b),

        (Value::Map(a), Value::Map(b)) => compare_maps(a, b),

        _ => value_type_rank(left).cmp(&value_type_rank(right)),
    }
}

/// Compares arrays lexicographically.
fn compare_arrays(left: &[Value], right: &[Value]) -> Ordering {
    for (left_value, right_value) in left.iter().zip(right.iter()) {
        let ordering = compare_sort_values(left_value, right_value);

        if ordering != Ordering::Equal {
            return ordering;
        }
    }

    left.len().cmp(&right.len())
}

/// Compares maps lexicographically by key, then by value.
fn compare_maps(
    left: &std::collections::BTreeMap<String, Value>,
    right: &std::collections::BTreeMap<String, Value>,
) -> Ordering {
    for ((left_key, left_value), (right_key, right_value)) in left.iter().zip(right.iter()) {
        let key_ordering = left_key.cmp(right_key);

        if key_ordering != Ordering::Equal {
            return key_ordering;
        }

        let value_ordering = compare_sort_values(left_value, right_value);

        if value_ordering != Ordering::Equal {
            return value_ordering;
        }
    }

    left.len().cmp(&right.len())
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

#[cfg(test)]
mod comparator_tests {
    use std::cmp::Ordering;

    use aduna_data_core::Value;

    use super::compare_sort_values;

    fn sample_values() -> Vec<Value> {
        let mut map = std::collections::BTreeMap::new();
        map.insert("score".to_owned(), Value::Integer(10));

        vec![
            Value::Null,
            Value::Boolean(false),
            Value::Boolean(true),
            Value::Integer(i64::MIN),
            Value::Integer(-1),
            Value::Integer(0),
            Value::Integer(1),
            Value::Integer(i64::MAX),
            Value::Float(f64::NEG_INFINITY),
            Value::Float(-1.5),
            Value::Float(-0.0),
            Value::Float(0.0),
            Value::Float(1.5),
            Value::Float(f64::INFINITY),
            Value::Float(f64::NAN),
            Value::Text("alpha".to_owned()),
            Value::Text("beta".to_owned()),
            Value::Bytes(vec![1, 2]),
            Value::Array(vec![
                Value::Integer(1),
                Value::Array(vec![Value::Boolean(true)]),
            ]),
            Value::Map(map),
        ]
    }

    #[test]
    fn comparator_is_reflexive() {
        for value in sample_values() {
            assert_eq!(compare_sort_values(&value, &value), Ordering::Equal);
        }
    }

    #[test]
    fn comparator_is_symmetric() {
        let values = sample_values();

        for left in &values {
            for right in &values {
                let forward = compare_sort_values(left, right);
                let reverse = compare_sort_values(right, left);

                assert_eq!(forward, reverse.reverse(), "Comparison is not symmetric");
            }
        }
    }

    #[test]
    fn comparator_is_transitive() {
        let values = sample_values();

        for a in &values {
            for b in &values {
                for c in &values {
                    let ab = compare_sort_values(a, b);
                    let bc = compare_sort_values(b, c);
                    let ac = compare_sort_values(a, c);

                    if ab != Ordering::Greater && bc != Ordering::Greater {
                        assert_ne!(ac, Ordering::Greater, "Comparator is not transitive");
                    }
                }
            }
        }
    }
}
