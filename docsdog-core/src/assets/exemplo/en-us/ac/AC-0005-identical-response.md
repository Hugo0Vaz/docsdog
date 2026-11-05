---
id: AC-0005
titulo: "Identical response for registered or unregistered e-mail"
status: aprovado
versao: 1
responsavel: "Security Team"
verifica: [REQ-0005]
contexto: UC-0001
automatizado: true
teste_ref: "tests/password_recovery/test_enumeration.py::test_identical_response"
---

# AC-0005 — Identical response for registered or unregistered e-mail

## Scenario

```gherkin
Given two e-mail addresses, one registered and one not
When a password reset is requested for each of them
Then the responses and response times are indistinguishable from each other
```
