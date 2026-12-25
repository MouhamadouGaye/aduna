//! In-memory registry for native object relations.

use std::collections::{BTreeMap, BTreeSet};

use aduna_types::{ObjectId, RelationId};

use crate::{DataRelation, Value};

/// Stores relations in deterministic identifier order.
#[derive(Debug, Default)]
pub(crate) struct RelationRegistry {
    relations: BTreeMap<RelationId, DataRelation>,
    incoming: BTreeMap<ObjectId, BTreeSet<RelationId>>,
    outgoing: BTreeMap<ObjectId, BTreeSet<RelationId>>,
}

impl RelationRegistry {
    /// Inserts a relation and updates both secondary indexes.
    ///
    /// Returns false if its identifier already exists.
    pub(crate) fn insert(&mut self, relation: DataRelation) -> bool {
        let id = relation.id();

        if self.relations.contains_key(&id) {
            return false;
        }

        let source = relation.source();
        let target = relation.target();

        self.relations.insert(id, relation);
        self.outgoing.entry(source).or_default().insert(id);
        self.incoming.entry(target).or_default().insert(id);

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

    /// Removes a relation and updates both secondary indexes.
    pub(crate) fn remove(&mut self, id: RelationId) -> Option<DataRelation> {
        let relation = self.relations.remove(&id)?;

        Self::remove_index_entry(&mut self.outgoing, relation.source(), id);
        Self::remove_index_entry(&mut self.incoming, relation.target(), id);

        Some(relation)
    }

    fn remove_index_entry(
        index: &mut BTreeMap<ObjectId, BTreeSet<RelationId>>,
        object: ObjectId,
        relation: RelationId,
    ) {
        let should_remove = if let Some(ids) = index.get_mut(&object) {
            ids.remove(&relation);
            ids.is_empty()
        } else {
            false
        };

        if should_remove {
            index.remove(&object);
        }
    }

    /// Returns whether an object participates in any relation.
    #[must_use]
    pub(crate) fn has_relations(&self, object: ObjectId) -> bool {
        self.outgoing.contains_key(&object) || self.incoming.contains_key(&object)
    }

    /// Returns all relations involving an object.
    #[must_use]
    pub(crate) fn for_object(&self, object: ObjectId) -> Vec<&DataRelation> {
        let mut ids = BTreeSet::new();

        if let Some(outgoing) = self.outgoing.get(&object) {
            ids.extend(outgoing.iter().copied());
        }

        if let Some(incoming) = self.incoming.get(&object) {
            ids.extend(incoming.iter().copied());
        }

        ids.into_iter()
            .filter_map(|id| self.relations.get(&id))
            .collect()
    }

    pub(crate) fn has_outgoing_relation(
        &self,
        source: ObjectId,
        target: ObjectId,
        kind: Option<&str>,
    ) -> bool {
        self.outgoing.get(&source).is_some_and(|ids| {
            ids.iter().any(|id| {
                self.relations.get(id).is_some_and(|relation| {
                    relation.target() == target
                        && kind.is_none_or(|expected| relation.kind() == expected)
                })
            })
        })
    }

    pub(crate) fn has_incoming_relation(
        &self,
        source: ObjectId,
        target: ObjectId,
        kind: Option<&str>,
    ) -> bool {
        self.incoming.get(&target).is_some_and(|ids| {
            ids.iter().any(|id| {
                self.relations.get(id).is_some_and(|relation| {
                    relation.source() == source
                        && kind.is_none_or(|expected| relation.kind() == expected)
                })
            })
        })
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
