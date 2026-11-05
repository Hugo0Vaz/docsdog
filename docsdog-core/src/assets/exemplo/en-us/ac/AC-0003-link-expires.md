---
id: AC-0003
titulo: "Link expires after 30 minutes"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0003]
contexto: UC-0001
automatizado: true
teste_ref: "tests/password_recovery/test_link_expiration.py::test_link_expires"
---

# AC-0003 — Link expires after 30 minutes

## Scenario

```gherkin
Given a password reset link issued more than 30 minutes ago
When the user tries to open it
Then the system rejects the link and reports that it is no longer valid
```
