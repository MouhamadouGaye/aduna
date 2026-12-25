/// Direction used when sorting query results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// Sort from the smallest value to the largest.
    Ascending,
    /// Sort from the largest value to the smallest.
    Descending,
}

/// A field used to sort query results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SortClause {
    field: String,
    direction: SortDirection,
}

impl SortClause {
    pub(crate) fn new(field: impl Into<String>, direction: SortDirection) -> Self {
        Self {
            field: field.into(),
            direction,
        }
    }

    pub(crate) fn field(&self) -> &str {
        &self.field
    }

    pub(crate) fn direction(&self) -> SortDirection {
        self.direction
    }
}
