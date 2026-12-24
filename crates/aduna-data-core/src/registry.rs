// In-memory object registry.

use std::collections::BTreeMap;

use aduna_types::ObjectId;

use crate::Value;
use crate::object::{DataObject, new_object};

/// Errors returned by the object registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataError {
    /// An object with this identifier already exists.
    ObjectAlreadyExists(ObjectId),

    /// The requested object does not exist.
    ObjectNotFound(ObjectId),

    /// The object revision counter cannot be incremented.
    RevisionOverflow(ObjectId),

    /// An object cannot be deleted while relations reference it.
    ObjectHasRelations(ObjectId),

    /// A relation with this identifier already exists.
    RelationAlreadyExists(aduna_types::RelationId),

    /// The requested relation does not exist.
    RelationNotFound(aduna_types::RelationId),

    /// The relation type cannot be empty.
    InvalidRelationKind,
}

/// Stores and manages native ADUNA objects.
#[derive(Debug, Default)]
pub struct ObjectRegistry {
    objects: BTreeMap<ObjectId, DataObject>,
}

impl ObjectRegistry {
    /// Creates an empty object registry for unit tests.
    #[cfg(test)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Creates an object.
    ///
    /// # Errors
    ///
    /// Returns `ObjectAlreadyExists` if the identifier is registered.
    pub fn create(
        &mut self,
        id: ObjectId,
        fields: BTreeMap<String, Value>,
    ) -> Result<(), DataError> {
        if self.objects.contains_key(&id) {
            return Err(DataError::ObjectAlreadyExists(id));
        }

        self.objects.insert(id, new_object(id, fields));
        Ok(())
    }

    /// Restores an existing object without changing its revision.
    ///
    /// # Errors
    ///
    /// Returns `ObjectAlreadyExists` if the identifier is registered.
    pub(crate) fn insert_restored(&mut self, object: DataObject) -> Result<(), DataError> {
        let id = object.id();

        if self.objects.contains_key(&id) {
            return Err(DataError::ObjectAlreadyExists(id));
        }

        self.objects.insert(id, object);
        Ok(())
    }

    /// Reads an object by identifier.
    #[must_use]
    pub fn get(&self, id: ObjectId) -> Option<&DataObject> {
        self.objects.get(&id)
    }

    /// Returns all registered objects.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &DataObject> {
        self.objects.values()
    }

    /// Replaces all fields of an existing object.
    ///
    /// # Errors
    ///
    /// Returns an error if the object does not exist or its revision overflows.
    pub fn replace_fields(
        &mut self,
        id: ObjectId,
        fields: BTreeMap<String, Value>,
    ) -> Result<(), DataError> {
        let object = self
            .objects
            .get_mut(&id)
            .ok_or(DataError::ObjectNotFound(id))?;

        if !object.replace_fields(fields) {
            return Err(DataError::RevisionOverflow(id));
        }

        Ok(())
    }

    /// Deletes an object and returns its previous contents.
    ///
    /// # Errors
    ///
    /// Returns `ObjectNotFound` if the object does not exist.
    pub fn delete(&mut self, id: ObjectId) -> Result<DataObject, DataError> {
        self.objects
            .remove(&id)
            .ok_or(DataError::ObjectNotFound(id))
    }

    /// Returns the number of registered objects.
    #[must_use]
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// Returns whether the registry is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}
