#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use crate::object::DataObject;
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
    fn rejects_updates_when_revision_is_at_maximum() {
        let id = ObjectId::from_u128(42);
        let initial_fields = sample_fields();

        let object = DataObject::from_persisted(id, initial_fields.clone(), u64::MAX).unwrap();

        let mut store = DataStore::new();
        store.restore_object(object).unwrap();

        let mut updated_fields = BTreeMap::new();
        updated_fields.insert(
            "name".to_owned(),
            Value::Text("SHOULD NOT BE SAVED".to_owned()),
        );

        assert_eq!(
            store.update_object(id, updated_fields),
            Err(DataError::RevisionOverflow(id))
        );

        let object = store.get_object(id).unwrap();

        assert_eq!(object.revision(), u64::MAX);
        assert_eq!(object.fields(), &initial_fields);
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
    fn relation_indexes_preserve_other_relations_after_multiple_deletions() {
        let mut store = DataStore::new();

        let a = ObjectId::from_u128(1);
        let b = ObjectId::from_u128(2);
        let c = ObjectId::from_u128(3);

        for id in [a, b, c] {
            store.create_object(id, BTreeMap::new()).unwrap();
        }

        // Two relations share the same source and target but have different kinds.
        store
            .create_relation(
                RelationId::from_u128(10),
                a,
                b,
                "owns".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        store
            .create_relation(
                RelationId::from_u128(11),
                a,
                b,
                "follows".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        // Additional relations share the same objects in the indexes.
        store
            .create_relation(
                RelationId::from_u128(12),
                a,
                c,
                "owns".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        store
            .create_relation(
                RelationId::from_u128(13),
                c,
                b,
                "owns".to_owned(),
                BTreeMap::new(),
            )
            .unwrap();

        assert_eq!(store.relations_for(a).len(), 3);
        assert_eq!(store.relations_for(b).len(), 3);
        assert_eq!(store.relations_for(c).len(), 2);

        // Removing one relation must not remove the other relation
        // between the same source and target.
        store.delete_relation(RelationId::from_u128(10)).unwrap();

        assert!(store.has_outgoing_relation(a, b, None));
        assert!(!store.has_outgoing_relation(a, b, Some("owns")));
        assert!(store.has_outgoing_relation(a, b, Some("follows")));

        assert!(store.has_incoming_relation(a, b, None));
        assert!(store.has_incoming_relation(c, b, Some("owns")));

        assert_eq!(store.relations_for(a).len(), 2);
        assert_eq!(store.relations_for(b).len(), 2);

        // Removing the second relation must clear only the a -> b entries.
        store.delete_relation(RelationId::from_u128(11)).unwrap();

        assert!(!store.has_outgoing_relation(a, b, None));
        assert!(!store.has_incoming_relation(a, b, None));

        // Unrelated relations must remain indexed.
        assert!(store.has_outgoing_relation(a, c, Some("owns")));
        assert!(store.has_outgoing_relation(c, b, Some("owns")));

        assert_eq!(store.relations_for(a).len(), 1);
        assert_eq!(store.relations_for(b).len(), 1);
        assert_eq!(store.relations_for(c).len(), 2);

        // Removing the final incoming relation allows b to be deleted.
        store.delete_relation(RelationId::from_u128(13)).unwrap();

        assert!(!store.has_incoming_relation(c, b, None));
        assert!(store.delete_object(b).is_ok());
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

    #[test]
    fn relation_indexes_match_a_full_scan_of_registered_relations() {
        let mut store = DataStore::new();

        let a = ObjectId::from_u128(1);
        let b = ObjectId::from_u128(2);
        let c = ObjectId::from_u128(3);
        let d = ObjectId::from_u128(4);

        for id in [a, b, c, d] {
            store.create_object(id, BTreeMap::new()).unwrap();
        }

        let relations = [
            (10, a, b, "owns"),
            (11, a, b, "follows"),
            (12, b, c, "owns"),
            (13, c, a, "references"),
            (14, d, d, "self"),
            (15, b, a, "owns"),
        ];

        for (id, source, target, kind) in relations {
            store
                .create_relation(
                    RelationId::from_u128(id),
                    source,
                    target,
                    kind.to_owned(),
                    BTreeMap::new(),
                )
                .unwrap();
        }

        let object_ids = [a, b, c, d];
        let kinds = [
            None,
            Some("owns"),
            Some("follows"),
            Some("references"),
            Some("self"),
            Some("missing"),
        ];

        // Compare relations_for() with a full scan.
        for object_id in object_ids {
            let expected: std::collections::BTreeSet<_> = store
                .iter_relations()
                .filter(|relation| relation.source() == object_id || relation.target() == object_id)
                .map(crate::DataRelation::id)
                .collect();

            let actual: std::collections::BTreeSet<_> = store
                .relations_for(object_id)
                .into_iter()
                .map(crate::DataRelation::id)
                .collect();

            assert_eq!(
                actual, expected,
                "Incorrect relation index for object {object_id}"
            );
        }

        // Compare outgoing and incoming lookups with a full scan.
        for source in object_ids {
            for target in object_ids {
                for kind in kinds {
                    let expected = store.iter_relations().any(|relation| {
                        relation.source() == source
                            && relation.target() == target
                            && kind.is_none_or(|expected_kind| relation.kind() == expected_kind)
                    });

                    assert_eq!(
                        store.has_outgoing_relation(source, target, kind),
                        expected,
                        "Outgoing index mismatch: {source} -> {target}, kind={kind:?}"
                    );

                    assert_eq!(
                        store.has_incoming_relation(source, target, kind),
                        expected,
                        "Incoming index mismatch: {source} -> {target}, kind={kind:?}"
                    );
                }
            }
        }
    }
}
