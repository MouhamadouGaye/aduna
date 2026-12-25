//! Relation-based query filters.

use aduna_types::ObjectId;

/// Direction used to match object relations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationDirection {
    /// Match outgoing relations.
    Outgoing,
    /// Match incoming relations.
    Incoming,
}

/// Filter based on an object's relations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationFilter {
    object_id: ObjectId,
    kind: Option<String>,
    direction: RelationDirection,
}

impl RelationFilter {
    /// Creates a relation filter.
    #[must_use]
    pub fn new(object_id: ObjectId, direction: RelationDirection) -> Self {
        Self {
            object_id,
            kind: None,
            direction,
        }
    }

    /// Restricts the filter to a relation kind.
    #[must_use]
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    /// Returns the referenced object identifier.
    #[must_use]
    pub fn object_id(&self) -> ObjectId {
        self.object_id
    }

    /// Returns the optional relation kind.
    #[must_use]
    pub fn relation_kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// Returns the relation direction.
    #[must_use]
    pub fn direction(&self) -> RelationDirection {
        self.direction
    }
}
