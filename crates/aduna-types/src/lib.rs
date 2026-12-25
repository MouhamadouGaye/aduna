//! Shared type primitives for the ADUNA OS project.
//!
//! This crate is deliberately host-testable and contains no kernel or hardware code.
//aduna-os/crates/aduna-types/src/lib.rs
use core::fmt;

/// Stable identifier for an object managed by an ADUNA service.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ObjectId(u128);

impl ObjectId {
    /// Creates an identifier from its raw 128-bit representation.
    #[must_use]
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    /// Returns the raw 128-bit representation.
    #[must_use]
    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:032x}", self.0)
    }
}

/// Stable identifier for a relation between data objects.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RelationId(u128);

impl RelationId {
    /// Creates a relation identifier from its raw 128-bit representation.
    #[must_use]
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    /// Returns the raw 128-bit representation.
    #[must_use]
    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

impl fmt::Display for RelationId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:032x}", self.0)
    }
}

/// Identifier for a service endpoint.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ServiceId(u64);

impl ServiceId {
    /// Creates a service identifier.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the numeric identifier.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A permission bit understood by a service policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Permission {
    /// Read an object or resource.
    Read = 0,
    /// Create a new object or resource.
    Create = 1,
    /// Modify an existing object or resource.
    Update = 2,
    /// Remove an object or resource.
    Delete = 3,
    /// Subscribe to change notifications.
    Subscribe = 4,
}

/// A capability is an explicit grant; possession alone is not proof that
/// a request is valid. The receiving service must still validate its scope,
/// revocation state, and caller identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capability {
    subject: ServiceId,
    object: ObjectId,
    permission: Permission,
}

impl Capability {
    /// Creates a capability descriptor.
    #[must_use]
    pub const fn new(subject: ServiceId, object: ObjectId, permission: Permission) -> Self {
        Self {
            subject,
            object,
            permission,
        }
    }

    /// Returns the service to which this grant is assigned.
    #[must_use]
    pub const fn subject(self) -> ServiceId {
        self.subject
    }

    /// Returns the object covered by this grant.
    #[must_use]
    pub const fn object(self) -> ObjectId {
        self.object
    }

    /// Returns the granted permission.
    #[must_use]
    pub const fn permission(self) -> Permission {
        self.permission
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_id_round_trips() {
        let id = ObjectId::from_u128(42);

        assert_eq!(id.as_u128(), 42);
        assert_eq!(id.to_string(), format!("{:032x}", 42));
    }

    #[test]
    fn relation_id_round_trips() {
        let id = RelationId::from_u128(123);

        assert_eq!(id.as_u128(), 123);
        assert_eq!(id.to_string(), format!("{:032x}", 123));
    }

    #[test]
    fn capability_keeps_its_scope() {
        let service = ServiceId::new(7);
        let object = ObjectId::from_u128(99);
        let capability = Capability::new(service, object, Permission::Read);

        assert_eq!(capability.subject(), service);
        assert_eq!(capability.object(), object);
        assert_eq!(capability.permission(), Permission::Read);
    }
}
