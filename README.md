# ADUNA OS

**An independent, security-first operating-system research project.**

ADUNA OS is an ambitious open-source project to explore a new operating-system architecture built around a small microkernel, capability-based isolation, a native non-SQL data engine, and carefully designed compatibility layers.

> **Status: early development / research prototype.** ADUNA OS is not currently bootable, production-ready, or a replacement for Windows, macOS, Linux, Android, or iOS. No security guarantees are made.

## Project principles

- Security by design: least privilege, explicit capabilities, isolation, and auditable interfaces.
- Small trusted computing base: keep privileged kernel functionality minimal.
- Native data model: structured objects and relationships through typed APIs; no SQL dependency in the native system data layer.
- Portability: define hardware abstraction boundaries before adding platform-specific drivers.
- Verifiability: tests, threat models, reproducible builds, and independent audits.

## Initial development target

The first engineering milestone is a host-testable Rust foundation. A bootable x86_64 UEFI/QEMU prototype will follow after the kernel interfaces and build strategy are specified.

## Repository layout

```text
.
├── crates/
│   └── aduna-types/       # Shared identifiers and capability primitives
├── docs/
│   ├── ARCHITECTURE.md
│   ├── DATA_MODEL.md
│   ├── SECURITY.md
│   └── ROADMAP.md
├── .github/workflows/ci.yml
├── Cargo.toml
└── rust-toolchain.toml
```

## Build and test

Install Rust using rustup, then run:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Contributing

Start with `CONTRIBUTING.md`. Security issues should be reported privately as described in `SECURITY.md`.

## License

The project license has not yet been selected. See `LICENSE-CHOICE.md` before reusing or distributing this code.
