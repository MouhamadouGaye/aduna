//! Query results.

use aduna_data_core::DataObject;

/// Results returned by the query engine.
#[derive(Debug)]
pub struct QueryResult<'a> {
    objects: Vec<&'a DataObject>,
}

impl<'a> QueryResult<'a> {
    /// Creates a query result.
    #[must_use]
    pub fn new(objects: Vec<&'a DataObject>) -> Self {
        Self { objects }
    }

    /// Returns the matched objects.
    #[must_use]
    pub fn objects(&self) -> &[&'a DataObject] {
        &self.objects
    }

    /// Returns the number of matched objects.
    #[must_use]
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// Returns whether the result is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}
