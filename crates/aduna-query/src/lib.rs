//! ADUNA QUERY.
//!
//! Query engine for ADUNA OS.
//! Provides structured queries over objects and relations.
//! ADUNA QUERY.
//!
//! Query engine for ADUNA OS.
//! Provides structured queries over objects and relations.

mod engine;
mod filter;
mod operator;
mod query;
mod relation_filter;
mod result;
mod sort;

#[cfg(test)]
mod tests;

pub use engine::QueryEngine;
pub use filter::Filter;
pub use operator::Operator;
pub use query::Query;
pub use relation_filter::{RelationDirection, RelationFilter};
pub use result::QueryResult;
pub use sort::SortDirection;
