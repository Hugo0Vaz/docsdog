---
id: AC-0002
titulo: "New password is set and sessions are ended"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0002]
contexto: UC-0001
automatizado: true
teste_ref: "tests/password_recovery/test_set_new_password.py::test_sessions_ended"
---

# AC-0002 — New password is set and sessions are ended

## Scenario

```gherkin
Given a user who opened a valid password reset link
When they submit a new password
Then the system updates the account password and ends every active session
```
