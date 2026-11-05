---
id: ADR-0001
titulo: "Use a signed, single-use token for the reset link"
status: aprovado
versao: 1
responsavel: "Security Team"
data_decisao: "2026-01-15"
decisores: [Platform Team, Security Team]
---

# ADR-0001 — Use a signed, single-use token for the reset link

## Context and Problem Statement

The password reset link (UC-0001) needs to identify the request securely, without
exposing the user's e-mail in the URL, and without allowing reuse after the first use
or after the expiration window defined in REQ-0003.

## Considered Options

- Opaque random token stored in the database, with an `id` and an expiration.
- Signed JWT containing the account `id` and the expiration, validated without a
  database lookup.

## Decision

Chosen option: "Signed JWT", because it allows validating expiration without an
extra database round trip and simplifies invalidation after first use (just record
the already-used `jti`).

### Consequences

- Good, because it removes a database lookup from the link validation hot path.
- Bad, because it requires a (still simple) mechanism to record used tokens and
  reject reuse before expiration.

## More Information

Directly affects REQ-0003 (expiration and single use) and the flow described in
UC-0001.
