//! Coordinated access to objects and relations.

use std::collections::BTreeMap;

use aduna_types::{ObjectId, RelationId};

use crate::Value;
use crate::object::DataObject;
use crate::registry::{DataError, ObjectRegistry};
use crate::relation::DataRelation;
use crate::relation_registry::RelationRegistry;

/// Central data store coordinating objects and relations.
#[derive(Debug, Default)]
pub struct DataStore {
    objects: ObjectRegistry,
    relations: RelationRegistry,
}

impl DataStore {
    /// Creates an empty data store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an object.
    ///
    /// # Errors
    ///
    /// Returns an error if the identifier already exists.
    pub fn create_object(
        &mut self,
        id: ObjectId,
        fields: BTreeMap<String, Value>,
    ) -> Result<(), DataError> {
        self.objects.create(id, fields)
    }

    /// Reads an object.
    #[must_use]
    pub fn get_object(&self, id: ObjectId) -> Option<&DataObject> {
        self.objects.get(id)
    }

    /// Replaces all fields of an existing object.
    ///
    /// The object's revision is incremented after a successful update.
    ///
    /// # Errors
    ///
    /// Returns an error if the object does not exist or its revision
    /// counter cannot be incremented.
    pub fn update_object(
        &mut self,
        id: ObjectId,
        fields: BTreeMap<String, Value>,
    ) -> Result<(), DataError> {
        self.objects.replace_fields(id, fields)
    }

    /// Deletes an object only if no relation references it.
    ///
    /// # Errors
    ///
    /// Returns an error if the object does not exist or is still related.
    pub fn delete_object(&mut self, id: ObjectId) -> Result<DataObject, DataError> {
        if self.objects.get(id).is_none() {
            return Err(DataError::ObjectNotFound(id));
        }

        if self.relations.has_relations(id) {
            return Err(DataError::ObjectHasRelations(id));
        }

        self.objects.delete(id)
    }

    /// Creates a directed relation between two existing objects.
    ///
    /// # Errors
    ///
    /// Returns an error if either object does not exist, the relation
    /// kind is empty, or the relation identifier is already registered.
    pub fn create_relation(
        &mut self,
        id: RelationId,
        source: ObjectId,
        target: ObjectId,
        kind: String,
        properties: BTreeMap<String, Value>,
    ) -> Result<(), DataError> {
        if self.objects.get(source).is_none() {
            return Err(DataError::ObjectNotFound(source));
        }

        if self.objects.get(target).is_none() {
            return Err(DataError::ObjectNotFound(target));
        }

        if kind.trim().is_empty() {
            return Err(DataError::InvalidRelationKind);
        }

        if self
            .relations
            .create(id, source, target, kind, properties)
            .is_none()
        {
            return Err(DataError::RelationAlreadyExists(id));
        }

        Ok(())
    }

    /// Reads a relation by identifier.
    #[must_use]
    pub fn get_relation(&self, id: RelationId) -> Option<&DataRelation> {
        self.relations.get(id)
    }

    /// Deletes a relation.
    ///
    /// # Errors
    ///
    /// Returns an error if the relation does not exist.
    pub fn delete_relation(&mut self, id: RelationId) -> Result<DataRelation, DataError> {
        self.relations
            .remove(id)
            .ok_or(DataError::RelationNotFound(id))
    }

    /// Returns all relations involving an object.
    #[must_use]
    pub fn relations_for(&self, object: ObjectId) -> Vec<&DataRelation> {
        self.relations.for_object(object)
    }

    /// Returns the number of registered objects.
    #[must_use]
    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    /// Returns the number of registered relations.
    #[must_use]
    pub fn relation_count(&self) -> usize {
        self.relations.len()
    }

    /// Returns whether the data store contains no objects or relations.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty() && self.relations.is_empty()
    }

    /// Iterates over all stored objects.
    pub fn iter_objects(&self) -> impl Iterator<Item = &DataObject> {
        self.objects.iter()
    }

    /// Iterates over all stored relations.
    pub fn iter_relations(&self) -> impl Iterator<Item = &DataRelation> {
        self.relations.iter()
    }

    pub(crate) fn objects_iter(&self) -> impl Iterator<Item = &crate::DataObject> {
        self.objects.iter()
    }

    pub(crate) fn relations_iter(&self) -> impl Iterator<Item = &crate::DataRelation> {
        self.relations.iter()
    }

    pub(crate) fn restore_object(
        &mut self,
        object: crate::DataObject,
    ) -> Result<(), crate::DataError> {
        self.objects.insert_restored(object)
    }

    pub(crate) fn restore_relation(&mut self, relation: crate::DataRelation) -> bool {
        self.relations.insert(relation)
    }

    /// Returns whether an outgoing relation exists between two objects.
    #[must_use]
    pub fn has_outgoing_relation(
        &self,
        source: ObjectId,
        target: ObjectId,
        kind: Option<&str>,
    ) -> bool {
        self.relations.has_outgoing_relation(source, target, kind)
    }

    /// Returns whether an incoming relation exists between two objects.
    #[must_use]
    pub fn has_incoming_relation(
        &self,
        source: ObjectId,
        target: ObjectId,
        kind: Option<&str>,
    ) -> bool {
        self.relations.has_incoming_relation(source, target, kind)
    }
}
