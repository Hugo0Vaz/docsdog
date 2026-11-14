# Core Model

Every DocsDog annotation represents a directed relationship:

```
Source ──Predicate──▶ Target
```

- **Source**: a code element (class, method, function, interface, trait, enum, module, …).
- **Predicate**: the semantic meaning of the link.
- **Target**: an external artifact identified by a URI-like string.

## Identifier Format

Targets use a three-part URI-like syntax:

```
<namespace>:<kind>:<identifier>
```

| Component  | Description                   |
| ---------- | ----------------------------- |
| namespace  | Registry owner                |
| kind       | Artifact category             |
| identifier | Namespace-specific identifier |

The specification reserves the **`docsdog`** namespace with standard artifact kinds
(see the [full specification](specification.md)).

External namespaces are also supported: `jira:issue:ERP-123`,
`github:repo:company/project#15`, `openapi:spec:billing:v1`, etc.

## Standard Predicates

| Category        | Predicates                                            |
|-----------------|-------------------------------------------------------|
| Traceability    | `implements`, `traces-to`, `requires`, `validates`, `tests` |
| Architecture    | `depends-on`, `owned-by`, `decision`, `replaces`, `deprecated-by` |
| Messaging       | `emits`, `consumes`                                   |
| Persistence     | `persists`, `maps-to`                                 |
| API             | `exposes`                                             |
| Security        | `authenticated-by`, `authorized-by`, `secured-by`     |
| Configuration   | `configured-by`, `feature-flag`                       |

Custom predicates are supported. Unknown predicates MUST be accepted by
compliant implementations.

## Optional Metadata

Each relationship may carry arbitrary key-value metadata:

```json
{
  "predicate": "requires",
  "target": "docsdog:requirement:REQ-014",
  "metadata": {
    "since": "2.1",
    "critical": true,
    "tags": ["payments", "security"]
  }
}
```

## Design Principles

- **Language Agnostic** — independent of any programming language.
- **Storage Agnostic** — targets identify artifacts, not locations.
- **Semantic** — relationships describe meaning, not implementation.
- **Extensible** — new predicates and namespaces without modifying the spec.
- **Minimal** — only the minimum to express a relationship.
- **Non-Intrusive** — must never alter program behavior.


Language-specific docs (installation, annotation syntax, CLI usage) live in each
implementation's own repository.

## Specification

The formal specification is at [specification.md](specification.md).

## Relation to the DocsDog CLI

This specification (CoreSPT) and the [DocsDog CLI](../docsdog-cli/README.md)
are independent projects sharing the DocsDog name, bridged by
`docsdog scan <scan.json>...`: the CLI consumes scan documents produced by
a CoreSPT extractor (this spec intentionally does not produce them itself —
that is delegated to per-language tools) and cross-references
`docsdog:<kind>:<id>` targets against its own US/UC/REQ/AC/ADR artifacts.
Only the `usecase`, `requirement`, `adr` and `userstory` kinds map to a CLI
artifact type (`UC`, `REQ`, `ADR`, `US`); every other kind and every
non-`docsdog` namespace is accepted and ignored for cross-referencing, per
§13/§16 of the specification. Acceptance Criteria have no corresponding
kind here — their traceability to code stays on the CLI side, via
`AC.teste_ref`.

JSON schemas:

- [Scan document](scan.schema.json) — top-level container.
- [Relationship](relationship.schema.json) — individual edge.
- [Scan example](scan-example.json) — complete example output.
