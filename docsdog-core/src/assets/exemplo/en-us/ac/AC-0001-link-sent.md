---
id: AC-0001
titulo: "Reset link is sent to the registered e-mail"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0001]
contexto: UC-0001
automatizado: true
teste_ref: "tests/password_recovery/test_send_link.py::test_link_sent"
---

# AC-0001 — Reset link is sent to the registered e-mail

## Scenario

```gherkin
Given a user with a registered e-mail address on the platform
When they request a password reset using that e-mail address
Then the system sends a password reset link to that e-mail address
```
