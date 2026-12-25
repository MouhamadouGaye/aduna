//! Query filters.

use aduna_data_core::Value;

use crate::Operator;

/// A condition applied to an object's field.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    field: String,
    operator: Operator,
    value: Option<Value>,
}

impl Filter {
    /// Creates an equality filter.
    #[must_use]
    pub fn equals(field: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: Operator::Equals,
            value: Some(value),
        }
    }

    /// Creates a not-equal filter.
    #[must_use]
    pub fn not_equals(field: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: Operator::NotEquals,
            value: Some(value),
        }
    }

    /// Creates a field-existence filter.
    #[must_use]
    pub fn exists(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            operator: Operator::Exists,
            value: None,
        }
    }

    /// Creates a field-absence filter.
    #[must_use]
    pub fn not_exists(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            operator: Operator::NotExists,
            value: None,
        }
    }

    /// Returns the field name.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// Returns the comparison operator.
    #[must_use]
    pub fn operator(&self) -> Operator {
        self.operator
    }

    /// Returns the comparison value, if any.
    #[must_use]
    pub fn value(&self) -> Option<&Value> {
        self.value.as_ref()
    }

    /// Creates a greater-than filter.
    #[must_use]
    pub fn greater_than(field: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: Operator::GreaterThan,
            value: Some(value),
        }
    }

    /// Creates a greater-than-or-equal filter.
    #[must_use]
    pub fn greater_than_or_equal(field: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: Operator::GreaterThanOrEqual,
            value: Some(value),
        }
    }

    /// Creates a less-than filter.
    #[must_use]
    pub fn less_than(field: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: Operator::LessThan,
            value: Some(value),
        }
    }

    /// Creates a less-than-or-equal filter.
    #[must_use]
    pub fn less_than_or_equal(field: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: Operator::LessThanOrEqual,
            value: Some(value),
        }
    }
}
