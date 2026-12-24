# Security architecture (draft)

## Core principles

1. Least privilege and explicit capability grants.
2. Small trusted computing base.
3. Isolation between services and applications.
4. Authenticated boot and signed updates.
5. Encryption with carefully managed keys.
6. Auditable policy decisions and security events.
7. Recovery paths that do not silently bypass authorization.

## AI safety boundary

ADUNA AI may classify events, recommend mitigations, and trigger pre-authorized containment actions. It must not receive unrestricted kernel authority, silently exfiltrate telemetry, or delete user data. High-impact actions require explicit policy authorization and an auditable record.

## Threat-model work required

Before claiming security properties, document assets, trust boundaries, attacker capabilities, attack surfaces, mitigations, residual risks, and test evidence.
