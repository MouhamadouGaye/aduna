//! Native object representation.

use std::collections::BTreeMap;

use aduna_types::ObjectId;

use crate::Value;

/// A data object managed by ADUNA DATA CORE.
#[derive(Clone, Debug, PartialEq)]
pub struct DataObject {
    id: ObjectId,
    fields: BTreeMap<String, Value>,
    revision: u64,
}

impl DataObject {
    /// Returns the object's identifier.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// Returns all object fields.
    #[must_use]
    pub fn fields(&self) -> &BTreeMap<String, Value> {
        &self.fields
    }

    /// Returns a field by name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.fields.get(name)
    }

    /// Returns the current object revision.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Replaces the fields and increments the revision.
    ///
    /// Returns false if the revision counter has reached its limit.
    pub(crate) fn replace_fields(&mut self, fields: BTreeMap<String, Value>) -> bool {
        let Some(next_revision) = self.revision.checked_add(1) else {
            return false;
        };

        self.fields = fields;
        self.revision = next_revision;
        true
    }

    /// Restores an object from persisted data.
    ///
    /// Returns None if the revision is zero.
    pub(crate) fn from_persisted(
        id: ObjectId,
        fields: BTreeMap<String, Value>,
        revision: u64,
    ) -> Option<Self> {
        if revision == 0 {
            return None;
        }

        Some(Self {
            id,
            fields,
            revision,
        })
    }
}

/// Creates a new object with its initial fields.
pub(crate) fn new_object(id: ObjectId, fields: BTreeMap<String, Value>) -> DataObject {
    DataObject {
        id,
        fields,
        revision: 1,
    }
}
