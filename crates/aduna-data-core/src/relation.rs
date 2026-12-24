//! Native relations between ADUNA data objects.

use std::collections::BTreeMap;

use aduna_types::{ObjectId, RelationId};

use crate::Value;

/// A directed relation between two data objects.
#[derive(Clone, Debug, PartialEq)]
pub struct DataRelation {
    id: RelationId,
    source: ObjectId,
    target: ObjectId,
    kind: String,
    properties: BTreeMap<String, Value>,
}

impl DataRelation {
    /// Returns the relation identifier.
    #[must_use]
    pub const fn id(&self) -> RelationId {
        self.id
    }

    /// Returns the source object identifier.
    #[must_use]
    pub const fn source(&self) -> ObjectId {
        self.source
    }

    /// Returns the target object identifier.
    #[must_use]
    pub const fn target(&self) -> ObjectId {
        self.target
    }

    /// Returns the relation type.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Returns the relation properties.
    #[must_use]
    pub fn properties(&self) -> &BTreeMap<String, Value> {
        &self.properties
    }

    /// Creates a relation internally.
    pub(crate) fn new(
        id: RelationId,
        source: ObjectId,
        target: ObjectId,
        kind: String,
        properties: BTreeMap<String, Value>,
    ) -> Self {
        Self {
            id,
            source,
            target,
            kind,
            properties,
        }
    }
}
