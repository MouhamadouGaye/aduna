//! In-memory registry for native object relations.

use std::collections::BTreeMap;

use aduna_types::{ObjectId, RelationId};

use crate::{DataRelation, Value};

/// Stores relations in deterministic identifier order.
#[derive(Debug, Default)]
pub(crate) struct RelationRegistry {
    relations: BTreeMap<RelationId, DataRelation>,
}

impl RelationRegistry {
    /// Inserts a relation.
    ///
    /// Returns false if its identifier already exists.
    pub(crate) fn insert(&mut self, relation: DataRelation) -> bool {
        if self.relations.contains_key(&relation.id()) {
            return false;
        }

        self.relations.insert(relation.id(), relation);
        true
    }

    /// Returns all registered relations.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &DataRelation> {
        self.relations.values()
    }

    /// Returns a relation by identifier.
    #[must_use]
    pub(crate) fn get(&self, id: RelationId) -> Option<&DataRelation> {
        self.relations.get(&id)
    }

    /// Removes a relation by identifier.
    pub(crate) fn remove(&mut self, id: RelationId) -> Option<DataRelation> {
        self.relations.remove(&id)
    }

    /// Returns whether an object participates in any relation.
    #[must_use]
    pub(crate) fn has_relations(&self, object: ObjectId) -> bool {
        self.relations
            .values()
            .any(|relation| relation.source() == object || relation.target() == object)
    }

    /// Returns all relations involving an object.
    #[must_use]
    pub(crate) fn for_object(&self, object: ObjectId) -> Vec<&DataRelation> {
        self.relations
            .values()
            .filter(|relation| relation.source() == object || relation.target() == object)
            .collect()
    }

    /// Returns the number of registered relations.
    #[must_use]
    pub(crate) fn len(&self) -> usize {
        self.relations.len()
    }

    /// Returns whether the registry is empty.
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        self.relations.is_empty()
    }

    /// Creates and inserts a relation.
    pub(crate) fn create(
        &mut self,
        id: RelationId,
        source: ObjectId,
        target: ObjectId,
        kind: String,
        properties: BTreeMap<String, Value>,
    ) -> Option<&DataRelation> {
        let relation = DataRelation::new(id, source, target, kind, properties);

        if !self.insert(relation) {
            return None;
        }

        self.get(id)
    }
}
