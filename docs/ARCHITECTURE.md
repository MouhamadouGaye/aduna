# ADUNA OS architecture (draft)

## Design direction

ADUNA is intended to use a microkernel architecture. The kernel should provide only the mechanisms that must run at the highest privilege level:

- address-space and memory primitives;
- thread scheduling and interrupt dispatch;
- capability-checked inter-process communication (IPC);
- minimal boot and hardware abstractions.

Drivers, filesystems, networking, data services, and policy services should run outside the kernel where practical.

## Proposed components

- **ADUNA BOOT** — verified boot chain and kernel handoff.
- **ADUNA CORE** — microkernel mechanisms.
- **ADUNA IPC** — typed, capability-checked service communication.
- **ADUNA DATA** — native structured data engine, independent of SQL.
- **ADUNA STORAGE** — durable storage and recovery.
- **ADUNA SHIELD** — security policy, auditing, and isolation services.
- **ADUNA AI** — optional advisory threat-detection service; never a root authority.
- **ADUNA BRIDGE** — compatibility environments, sandboxed by default.

## Compatibility reality

Universal compatibility is a long-term goal, not a launch promise. CPU architectures, boot firmware, drivers, application binary interfaces, operating-system APIs, hardware vendor restrictions, and software licenses differ. Compatibility must be delivered in tested stages.
