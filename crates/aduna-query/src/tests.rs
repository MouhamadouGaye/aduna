use std::collections::BTreeMap;

use aduna_data_core::{DataStore, Value};
use aduna_types::{ObjectId, RelationId};

use crate::{Filter, Query, QueryEngine, RelationDirection, RelationFilter};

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
