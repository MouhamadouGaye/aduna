//! ADUNA DATA CORE.
//!
//! The native object data engine for ADUNA OS.
///! This first implementation provides an in-memory object and relation store.
mod object;
mod persistence;
mod registry;
mod relation;
mod relation_registry;
mod store;
mod value;

pub use object::DataObject;
pub use persistence::PersistenceError;
pub use registry::DataError;
pub use relation::DataRelation;
pub use store::DataStore;
pub use value::Value;

#[cfg(test)]
mod tests;
