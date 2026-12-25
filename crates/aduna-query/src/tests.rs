use std::collections::BTreeMap;

use aduna_data_core::{DataStore, Value};
use aduna_types::{ObjectId, RelationId};

use crate::{Filter, Query, QueryEngine, RelationDirection, RelationFilter, SortDirection};

fn store_with_numeric_value(value: Value) -> DataStore {
    let mut store = DataStore::new();
    let mut fields = BTreeMap::new();

    fields.insert("age".to_owned(), value);

    store.create_object(ObjectId::from_u128(1), fields).unwrap();

    store
}

fn store_with_relations() -> DataStore {
    let mut store = DataStore::new();

    // Object 1: organization.
    store
        .create_object(ObjectId::from_u128(1), BTreeMap::new())
        .unwrap();

    // Object 2: member.
    let mut member_fields = BTreeMap::new();
    member_fields.insert("age".to_owned(), Value::Integer(30));

    store
        .create_object(ObjectId::from_u128(2), member_fields)
        .unwrap();

    // Object 3: another organization.
    store
        .create_object(ObjectId::from_u128(3), BTreeMap::new())
        .unwrap();

    // Member (2) belongs to organization (1).
    store
        .create_relation(
            RelationId::from_u128(1),
            ObjectId::from_u128(2),
            ObjectId::from_u128(1),
            "member_of".to_owned(),
            BTreeMap::new(),
        )
        .unwrap();

    store
}

#[test]
fn matches_greater_than_integer() {
    let store = store_with_numeric_value(Value::Integer(30));

    let query = Query::new().filter(Filter::greater_than("age", Value::Integer(18)));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 1);
}

#[test]
fn matches_less_than_integer() {
    let store = store_with_numeric_value(Value::Integer(15));

    let query = Query::new().filter(Filter::less_than("age", Value::Integer(18)));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 1);
}

#[test]
fn compares_integer_with_float() {
    let store = store_with_numeric_value(Value::Integer(20));

    let query = Query::new().filter(Filter::greater_than("age", Value::Float(19.5)));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 1);
}

#[test]
fn rejects_non_numeric_comparison() {
    let store = store_with_numeric_value(Value::Text("thirty".to_owned()));

    let query = Query::new().filter(Filter::greater_than("age", Value::Integer(18)));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 0);
}

#[test]
fn rejects_nan_comparison() {
    let store = store_with_numeric_value(Value::Float(f64::NAN));

    let query = Query::new().filter(Filter::greater_than("age", Value::Integer(18)));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 0);
}

#[test]
fn matches_outgoing_relation() {
    let store = store_with_relations();

    let query = Query::new().relation_filter(
        RelationFilter::new(ObjectId::from_u128(1), RelationDirection::Outgoing).kind("member_of"),
    );

    let result = QueryEngine::execute(&store, &query);

    assert_eq!(result.len(), 1);
    assert_eq!(result.objects()[0].id(), ObjectId::from_u128(2));
}

#[test]
fn matches_incoming_relation() {
    let store = store_with_relations();

    let query = Query::new().relation_filter(
        RelationFilter::new(ObjectId::from_u128(2), RelationDirection::Incoming).kind("member_of"),
    );

    let result = QueryEngine::execute(&store, &query);

    assert_eq!(result.len(), 1);
    assert_eq!(result.objects()[0].id(), ObjectId::from_u128(1));
}

#[test]
fn filters_relations_by_kind() {
    let store = store_with_relations();

    let query = Query::new().relation_filter(
        RelationFilter::new(ObjectId::from_u128(1), RelationDirection::Outgoing).kind("owns"),
    );

    assert_eq!(QueryEngine::execute(&store, &query).len(), 0);
}

#[test]
fn rejects_unmatched_relation_target() {
    let store = store_with_relations();

    let query = Query::new().relation_filter(RelationFilter::new(
        ObjectId::from_u128(3),
        RelationDirection::Outgoing,
    ));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 0);
}

#[test]
fn combines_field_and_relation_filters() {
    let store = store_with_relations();

    let query = Query::new()
        .filter(Filter::greater_than("age", Value::Integer(18)))
        .relation_filter(
            RelationFilter::new(ObjectId::from_u128(1), RelationDirection::Outgoing)
                .kind("member_of"),
        );

    let result = QueryEngine::execute(&store, &query);

    assert_eq!(result.len(), 1);
    assert_eq!(result.objects()[0].id(), ObjectId::from_u128(2));
}

fn store_with_ages() -> DataStore {
    let mut store = DataStore::new();

    let objects = [
        (1, Some(40)),
        (2, Some(20)),
        (3, Some(30)),
        (4, None),
        (5, Some(10)),
    ];

    for (id, age) in objects {
        let mut fields = BTreeMap::new();

        if let Some(age) = age {
            fields.insert("age".to_string(), Value::Integer(age));
        }

        store
            .create_object(ObjectId::from_u128(id), fields)
            .expect("object creation should succeed");
    }

    store
}

#[test]
fn sorts_objects_ascending() {
    let store = store_with_ages();

    let query = Query::new().order_by("age", SortDirection::Ascending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![5, 2, 3, 1, 4]);
}

#[test]
fn sorts_objects_descending() {
    let store = store_with_ages();

    let query = Query::new().order_by("age", SortDirection::Descending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![1, 3, 2, 5, 4]);
}

#[test]
fn keeps_missing_fields_last_when_sorting() {
    let store = store_with_ages();

    for direction in [SortDirection::Ascending, SortDirection::Descending] {
        let query = Query::new().order_by("age", direction);
        let result = QueryEngine::execute(&store, &query);

        assert_eq!(
            result
                .objects()
                .last()
                .expect("result should not be empty")
                .id(),
            ObjectId::from_u128(4)
        );
    }
}

#[test]
fn applies_limit_to_sorted_results() {
    let store = store_with_ages();

    let query = Query::new()
        .order_by("age", SortDirection::Ascending)
        .limit(2);

    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![5, 2]);
}

#[test]
fn applies_offset_to_sorted_results() {
    let store = store_with_ages();

    let query = Query::new()
        .order_by("age", SortDirection::Ascending)
        .offset(2);

    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![3, 1, 4]);
}

#[test]
fn combines_sort_limit_and_offset() {
    let store = store_with_ages();

    let query = Query::new()
        .order_by("age", SortDirection::Ascending)
        .offset(1)
        .limit(2);

    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![2, 3]);
}

#[test]
fn zero_limit_returns_no_results() {
    let store = store_with_ages();

    let query = Query::new().limit(0);
    let result = QueryEngine::execute(&store, &query);

    assert!(result.is_empty());
}

#[test]
fn offset_beyond_result_count_returns_no_results() {
    let store = store_with_ages();

    let query = Query::new().offset(10);
    let result = QueryEngine::execute(&store, &query);

    assert!(result.is_empty());
}

#[test]
fn compares_i64_max_below_f64_two_to_63() {
    let store = store_with_numeric_value(Value::Integer(i64::MAX));

    // 2^63 is representable as f64, but i64::MAX is strictly smaller.
    let query = Query::new().filter(Filter::less_than(
        "age",
        Value::Float(9_223_372_036_854_775_808.0),
    ));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 1);
}

#[test]
fn compares_i64_min_equal_to_f64_minus_two_to_63() {
    let store = store_with_numeric_value(Value::Integer(i64::MIN));
    let boundary = Value::Float(-9_223_372_036_854_775_808.0);

    let greater_query = Query::new().filter(Filter::greater_than("age", boundary.clone()));
    let less_query = Query::new().filter(Filter::less_than("age", boundary));

    assert_eq!(QueryEngine::execute(&store, &greater_query).len(), 0);
    assert_eq!(QueryEngine::execute(&store, &less_query).len(), 0);
}

#[test]
fn compares_i64_min_above_float_below_i64_range() {
    let store = store_with_numeric_value(Value::Integer(i64::MIN));

    // This value is strictly smaller than i64::MIN.
    let query = Query::new().filter(Filter::greater_than(
        "age",
        Value::Float(-9_223_372_036_854_777_856.0),
    ));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 1);
}

#[test]
fn compares_negative_integer_with_negative_fraction() {
    let store = store_with_numeric_value(Value::Integer(-1));

    let query = Query::new().filter(Filter::greater_than("age", Value::Float(-1.5)));

    assert_eq!(QueryEngine::execute(&store, &query).len(), 1);
}

#[test]
fn sorts_arrays_by_content() {
    let mut store = store_with_numeric_value(Value::Array(vec![
        Value::Integer(3),
        Value::Integer(1),
        Value::Integer(2),
    ]));

    let mut fields = BTreeMap::new();
    fields.insert(
        "age".to_owned(),
        Value::Array(vec![Value::Integer(1), Value::Integer(2)]),
    );

    store.create_object(ObjectId::from_u128(2), fields).unwrap();

    let query = Query::new().order_by("age", SortDirection::Ascending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![2, 1]);
}

#[test]
fn sorts_maps_by_content() {
    let mut store = DataStore::new();

    for (id, value) in [(1, Value::Integer(20)), (2, Value::Integer(10))] {
        let mut map = BTreeMap::new();
        map.insert("score".to_owned(), value);

        let mut fields = BTreeMap::new();
        fields.insert("data".to_owned(), Value::Map(map));

        store
            .create_object(ObjectId::from_u128(id), fields)
            .unwrap();
    }

    let query = Query::new().order_by("data", SortDirection::Ascending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![2, 1]);
}

#[test]
fn sorts_different_value_types_by_type_rank() {
    let mut store = DataStore::new();

    let values = [
        (1, Value::Text("text".to_owned())),
        (2, Value::Null),
        (3, Value::Boolean(false)),
        (4, Value::Bytes(vec![1])),
        (5, Value::Integer(10)),
    ];

    for (id, value) in values {
        let mut fields = BTreeMap::new();
        fields.insert("value".to_owned(), value);

        store
            .create_object(ObjectId::from_u128(id), fields)
            .unwrap();
    }

    let query = Query::new().order_by("value", SortDirection::Ascending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![2, 3, 5, 1, 4]);
}

#[test]
fn sorts_special_floats_ascending() {
    let mut store = DataStore::new();

    let values = [
        (1, f64::NEG_INFINITY),
        (2, -1.0),
        (3, -0.0),
        (4, 0.0),
        (5, 1.0),
        (6, f64::INFINITY),
        (7, f64::NAN),
        (8, f64::NAN),
    ];

    for (id, value) in values {
        let mut fields = BTreeMap::new();
        fields.insert("value".to_owned(), Value::Float(value));

        store
            .create_object(ObjectId::from_u128(id), fields)
            .unwrap();
    }

    let query = Query::new().order_by("value", SortDirection::Ascending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn sorts_special_floats_descending() {
    let mut store = DataStore::new();

    let values = [
        (1, f64::NEG_INFINITY),
        (2, -1.0),
        (3, -0.0),
        (4, 0.0),
        (5, 1.0),
        (6, f64::INFINITY),
        (7, f64::NAN),
        (8, f64::NAN),
    ];

    for (id, value) in values {
        let mut fields = BTreeMap::new();
        fields.insert("value".to_owned(), Value::Float(value));

        store
            .create_object(ObjectId::from_u128(id), fields)
            .unwrap();
    }

    let query = Query::new().order_by("value", SortDirection::Descending);
    let result = QueryEngine::execute(&store, &query);

    let ids: Vec<u128> = result
        .objects()
        .iter()
        .map(|object| object.id().as_u128())
        .collect();

    assert_eq!(ids, vec![7, 8, 6, 5, 3, 4, 2, 1]);
}
