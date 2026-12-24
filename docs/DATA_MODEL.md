# ADUNA DATA (draft)

## Goal

Provide a native data service for operating-system and application state without making SQL the system's primary interface.

## Initial model

- Typed records with stable identifiers.
- Explicit relationships between records.
- Namespaced schemas and versioned types.
- Capability-based read, write, and subscribe permissions.
- Atomic transactions and crash recovery.
- Append-only audit events for security-sensitive changes.

## API direction

Applications should use typed APIs and structured requests rather than string-built queries. The initial prototype should focus on an in-memory model and serialization tests before implementing durable storage.

## Important distinction

A native object/relationship API does not remove the need for database fundamentals. ADUNA DATA will still need consistency rules, indexing, concurrency control, durability, backups, migrations, and corruption recovery. SQL may later be supported as an optional compatibility interface, but it is not required by the native API.
