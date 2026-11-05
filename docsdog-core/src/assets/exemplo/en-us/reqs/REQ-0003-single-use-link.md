---
id: REQ-0003
titulo: "Single-use, time-limited reset link"
status: aprovado
versao: 1
responsavel: "Security Team"
tipo: nao_funcional
categoria: seguranca
escopo: local
origem: [UC-0001]
restringe: [REQ-0001, REQ-0002]
metrica:
  medida: "link validity window"
  alvo: "expires within 30 minutes of being sent and is invalidated after first use"
decisoes: [ADR-0001]
---

# REQ-0003 — Single-use, time-limited reset link

## Statement

The password reset link shall expire within 30 minutes of being sent and shall
become invalid after its first use.

## Rationale

Reduces the exposure window if the link is intercepted or leaked, and prevents reuse
by third parties.
