---
id: REQ-0002
titulo: "Set a new password from the link"
status: aprovado
versao: 1
responsavel: "Product Team"
tipo: funcional
origem: [UC-0001]
depende_de: [REQ-0001]
---

# REQ-0002 — Set a new password from the link

## Statement

When the user opens a valid reset link and submits a new password, the system shall
update the account password and end all active sessions for that account.

## Rationale

Ensures the new password consistently replaces the old one and that potentially
compromised sessions are terminated.
