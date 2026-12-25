//! Query definitions.

use crate::{Filter, RelationFilter};

/// A query describing which objects should be selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    filters: Vec<Filter>,
    relation_filters: Vec<RelationFilter>,
}

impl Query {
    /// Creates an empty query.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a field filter to the query.
    #[must_use]
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    /// Adds a relation filter to the query.
    #[must_use]
    pub fn relation_filter(mut self, filter: RelationFilter) -> Self {
        self.relation_filters.push(filter);
        self
    }

    /// Returns all field filters.
    #[must_use]
    pub fn filters(&self) -> &[Filter] {
        &self.filters
    }

    /// Returns all relation filters.
    #[must_use]
    pub fn relation_filters(&self) -> &[RelationFilter] {
        &self.relation_filters
    }
}
