//! Native values supported by ADUNA DATA CORE.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A native data value.
///
/// Values can be composed into arrays and nested objects.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// An empty value.
    Null,
    /// A boolean.
    Boolean(bool),
    /// A signed 64-bit integer.
    Integer(i64),
    /// A 64-bit floating-point number.
    Float(f64),
    /// A UTF-8 string.
    Text(String),
    /// A byte sequence.
    Bytes(Vec<u8>),
    /// An ordered collection of values.
    Array(Vec<Value>),
    /// A nested object with named fields.
    Map(BTreeMap<String, Value>),
}
