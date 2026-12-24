# Security policy

ADUNA OS is an experimental project and is not suitable for protecting sensitive or production workloads.

## Reporting

Do not publish exploitable vulnerabilities in an issue. Until a private security contact is established, contact the repository maintainers through GitHub's private vulnerability reporting feature if enabled.

## Current security posture

- The current code is a host-testable foundation, not a secure kernel.
- No formal verification or independent security audit has been completed.
- The `unsafe_code = "forbid"` workspace lint applies to current Rust crates; future hardware-specific code will require narrowly scoped review and documented safety invariants.
