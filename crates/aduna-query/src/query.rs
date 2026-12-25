// Query definitions.

use crate::sort::SortClause;
use crate::{Filter, RelationFilter, SortDirection};

/// A query describing which objects should be selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    filters: Vec<Filter>,
    relation_filters: Vec<RelationFilter>,
    sorts: Vec<SortClause>,
    limit: Option<usize>,
    offset: usize,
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

    /// Adds a sorting criterion.
    ///
    /// Multiple calls define sorting priority from first to last.
    #[must_use]
    pub fn order_by(mut self, field: impl Into<String>, direction: SortDirection) -> Self {
        self.sorts.push(SortClause::new(field, direction));
        self
    }

    /// Limits the maximum number of returned objects.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Skips the specified number of objects.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = offset;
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

    /// Returns all sorting criteria.
    #[must_use]
    pub(crate) fn sorts(&self) -> &[SortClause] {
        &self.sorts
    }

    /// Returns the maximum number of results.
    #[must_use]
    pub fn result_limit(&self) -> Option<usize> {
        self.limit
    }

    /// Returns the number of results to skip.
    #[must_use]
    pub fn result_offset(&self) -> usize {
        self.offset
    }
}
