#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use aduna_types::{ObjectId, RelationId};
    use std::collections::BTreeMap;

    use crate::registry::ObjectRegistry;
    use crate::{DataError, DataStore, Value};

    fn sample_fields() -> BTreeMap<String, Value> {
        let mut fields = BTreeMap::new();

        fields.insert("name".to_owned(), Value::Text("ADUNA".to_owned()));
        fields.insert("version".to_owned(), Value::Integer(1));

        fields
    }

    #[test]
    fn creates_and_reads_an_object() {
        let mut registry = ObjectRegistry::new();
        let id = ObjectId::from_u128(1);

        registry.create(id, sample_fields()).unwrap();

        let object = registry.get(id).unwrap();

        assert_eq!(object.get("name"), Some(&Value::Text("ADUNA".to_owned())));
        assert_eq!(object.revision(), 1);
    }

    #[test]
    fn rejects_duplicate_identifiers() {
        let mut registry = ObjectRegistry::new();
        let id = ObjectId::from_u128(1);

        registry.create(id, sample_fields()).unwrap();

        assert_eq!(
            registry.create(id, BTreeMap::new()),
            Err(DataError::ObjectAlreadyExists(id))
        );
    }

    #[test]
    fn updates_an_object_and_increments_revision() {
        let mut registry = ObjectRegistry::new();
        let id = ObjectId::from_u128(2);

        registry.create(id, sample_fields()).unwrap();

        let mut updated_fields = BTreeMap::new();
        updated_fields.insert("name".to_owned(), Value::Text("ADUNA OS".to_owned()));

        registry.replace_fields(id, updated_fields).unwrap();

        let object = registry.get(id).unwrap();

        assert_eq!(object.revision(), 2);
        assert_eq!(
            object.get("name"),
            Some(&Value::Text("ADUNA OS".to_owned()))
        );
        assert_eq!(object.get("version"), None);
    }

    #[test]
    fn deletes_an_object() {
        let mut registry = ObjectRegistry::new();
        let id = ObjectId::from_u128(3);

        registry.create(id, sample_fields()).unwrap();

        let deleted = registry.delete(id).unwrap();

        assert_eq!(deleted.id(), id);
        assert!(registry.get(id).is_none());
        assert!(registry.is_empty());
    }

    #[test]
    fn reports_missing_objects() {
        let mut registry = ObjectRegistry::new();
        let id = ObjectId::from_u128(99);

        assert_eq!(
            registry.delete(id).unwrap_err(),
            DataError::ObjectNotFound(id)
        );
    }

    #[test]
    fn creates_a_relation_between_existing_objects() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(10);
        let target = ObjectId::from_u128(20);
        let relation_id = RelationId::from_u128(100);

        store.create_object(source, BTreeMap::new()).unwrap();
        store.create_object(target, BTreeMap::new()).unwrap();

        store
            .create_relation(
                relation_id,
                source,
                target,
                "owns".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        let relation = store.get_relation(relation_id).unwrap();

        assert_eq!(relation.source(), source);
        assert_eq!(relation.target(), target);
        assert_eq!(relation.kind(), "owns");
        assert_eq!(store.relation_count(), 1);
    }

    #[test]
    fn rejects_a_relation_with_a_missing_endpoint() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(10);
        let missing_target = ObjectId::from_u128(99);

        store.create_object(source, BTreeMap::new()).unwrap();

        let result = store.create_relation(
            RelationId::from_u128(100),
            source,
            missing_target,
            "owns".to_owned(),
            BTreeMap::new(),
        );

        assert_eq!(result, Err(DataError::ObjectNotFound(missing_target)));
        assert_eq!(store.relation_count(), 0);
    }

    #[test]
    fn prevents_deleting_an_object_with_relations() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(10);
        let target = ObjectId::from_u128(20);
        let relation_id = RelationId::from_u128(100);

        store.create_object(source, BTreeMap::new()).unwrap();
        store.create_object(target, BTreeMap::new()).unwrap();

        store
            .create_relation(
                relation_id,
                source,
                target,
                "owns".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        assert_eq!(
            store.delete_object(source),
            Err(DataError::ObjectHasRelations(source))
        );

        assert!(store.get_object(source).is_some());
    }

    #[test]
    fn allows_deleting_an_object_after_its_relations_are_removed() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(10);
        let target = ObjectId::from_u128(20);
        let relation_id = RelationId::from_u128(100);

        store.create_object(source, BTreeMap::new()).unwrap();
        store.create_object(target, BTreeMap::new()).unwrap();

        store
            .create_relation(
                relation_id,
                source,
                target,
                "owns".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        store.delete_relation(relation_id).unwrap();
        store.delete_object(source).unwrap();

        assert!(store.get_object(source).is_none());
        assert_eq!(store.relation_count(), 0);
    }

    #[test]
    fn rejects_empty_relation_kinds() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(10);
        let target = ObjectId::from_u128(20);

        store.create_object(source, BTreeMap::new()).unwrap();
        store.create_object(target, BTreeMap::new()).unwrap();

        assert_eq!(
            store.create_relation(
                RelationId::from_u128(100),
                source,
                target,
                "   ".to_owned(),
                BTreeMap::new(),
            ),
            Err(DataError::InvalidRelationKind)
        );
    }

    #[test]
    fn updates_an_object_through_the_data_store() {
        let mut store = DataStore::new();
        let id = ObjectId::from_u128(1);

        let mut initial_fields = BTreeMap::new();
        initial_fields.insert("name".to_owned(), Value::Text("ADUNA".to_owned()));

        store.create_object(id, initial_fields).unwrap();

        let mut updated_fields = BTreeMap::new();
        updated_fields.insert("name".to_owned(), Value::Text("ADUNA OS".to_owned()));

        store.update_object(id, updated_fields).unwrap();

        let object = store.get_object(id).unwrap();

        assert_eq!(
            object.get("name"),
            Some(&Value::Text("ADUNA OS".to_owned()))
        );
        assert_eq!(object.revision(), 2);
    }

    #[test]
    fn relation_indexes_track_outgoing_and_incoming_relations() {
        let mut store = DataStore::new();

        let a = ObjectId::from_u128(1);
        let b = ObjectId::from_u128(2);
        let c = ObjectId::from_u128(3);

        for id in [a, b, c] {
            store.create_object(id, BTreeMap::new()).unwrap();
        }

        store
            .create_relation(
                RelationId::from_u128(10),
                a,
                b,
                "connects".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        store
            .create_relation(
                RelationId::from_u128(11),
                c,
                a,
                "connects".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        assert_eq!(store.relations_for(a).len(), 2);
        assert_eq!(store.relations_for(b).len(), 1);
        assert_eq!(store.relations_for(c).len(), 1);
    }

    #[test]
    fn relation_indexes_are_updated_after_deletion() {
        let mut store = DataStore::new();

        let a = ObjectId::from_u128(1);
        let b = ObjectId::from_u128(2);

        store.create_object(a, BTreeMap::new()).unwrap();
        store.create_object(b, BTreeMap::new()).unwrap();

        let relation_id = RelationId::from_u128(10);

        store
            .create_relation(relation_id, a, b, "connects".to_owned(), BTreeMap::new())
            .unwrap();

        store.delete_relation(relation_id).unwrap();

        assert_eq!(store.relations_for(a).len(), 0);
        assert_eq!(store.relations_for(b).len(), 0);

        assert!(store.delete_object(a).is_ok());
        assert!(store.delete_object(b).is_ok());
    }

    #[test]
    fn relation_indexes_handle_self_referencing_relations() {
        let mut store = DataStore::new();

        let a = ObjectId::from_u128(1);

        store.create_object(a, BTreeMap::new()).unwrap();

        store
            .create_relation(
                RelationId::from_u128(10),
                a,
                a,
                "self_reference".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        let relations = store.relations_for(a);

        assert_eq!(relations.len(), 1);
        assert_eq!(relations[0].source(), a);
        assert_eq!(relations[0].target(), a);

        assert!(store.delete_object(a).is_err());
    }

    #[test]
    fn checks_outgoing_relations_by_target_and_kind() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(1);
        let target = ObjectId::from_u128(2);

        store.create_object(source, sample_fields()).unwrap();
        store.create_object(target, sample_fields()).unwrap();

        store
            .create_relation(
                RelationId::from_u128(10),
                source,
                target,
                "owns".to_string(),
                BTreeMap::new(),
            )
            .unwrap();

        assert!(store.has_outgoing_relation(source, target, None));
        assert!(store.has_outgoing_relation(source, target, Some("owns")));
        assert!(!store.has_outgoing_relation(source, target, Some("follows")));
        assert!(!store.has_outgoing_relation(target, source, None));
    }

    #[test]
    fn checks_incoming_relations_by_source_and_kind() {
        let mut store = DataStore::new();
        let source = ObjectId::from_u128(1);
        let target = ObjectId::from_u128(2);

        store.create_object(source, sample_fields()).unwrap();
        store.create_object(target, sample_fields()).unwrap();

        store
            .create_relation(
                RelationId::from_u128(10),
                source,
                target,
                "owns".to_string(),
                BTreeMap::new(),
            )
            .unwrap();

        assert!(store.has_incoming_relation(source, target, None));
        assert!(store.has_incoming_relation(source, target, Some("owns")));
        assert!(!store.has_incoming_relation(source, target, Some("follows")));
        assert!(!store.has_incoming_relation(target, source, None));
    }
}
