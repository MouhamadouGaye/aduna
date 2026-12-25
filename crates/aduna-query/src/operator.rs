//! Query comparison operators.

/// Comparison operators supported by the query engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    /// Values must be equal.
    Equals,
    /// Values must not be equal.
    NotEquals,
    /// The field must exist.
    Exists,
    /// The field must not exist.
    NotExists,
    /// Numeric value must be greater than the expected value.
    GreaterThan,
    /// Numeric value must be greater than or equal to the expected value.
    GreaterThanOrEqual,
    /// Numeric value must be less than the expected value.
    LessThan,
    /// Numeric value must be less than or equal to the expected value.
    LessThanOrEqual,
}
