# Roadmap

## Milestone 0 — Repository foundation
- [x] Establish workspace and project documentation.
- [x] Add shared type primitives and CI.
- [ ] Select and add an open-source license.
- [ ] Publish initial threat model and architecture decision records.

## Milestone 1 — Host-testable foundations
- [ ] Define kernel object and capability semantics.
- [ ] Specify IPC message framing and validation.
- [ ] Prototype ADUNA DATA typed records and relationships.

## Milestone 2 — Bootable research prototype
- [ ] Select supported x86_64 UEFI boot path.
- [ ] Boot in QEMU.
- [ ] Serial logging and panic handling.
- [ ] Memory map parsing and minimal physical memory allocator.

## Milestone 3 — Microkernel mechanisms
- [ ] Address-space isolation.
- [ ] Scheduling and timer interrupts.
- [ ] Capability-checked IPC.
- [ ] User-mode service boundary.

## Milestone 4 — Data and security services
- [ ] ADUNA DATA persistence and transactions.
- [ ] Storage recovery and integrity checks.
- [ ] Security policy and audit service.

## Milestone 5 — Compatibility and hardware expansion
- [ ] Driver framework.
- [ ] Networking and filesystem services.
- [ ] Sandboxed compatibility runtimes.
- [ ] Additional CPU architectures and device classes.
