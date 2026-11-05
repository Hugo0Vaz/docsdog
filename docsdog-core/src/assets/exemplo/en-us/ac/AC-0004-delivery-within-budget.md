---
id: AC-0004
titulo: "Link delivery stays within budget under load"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0004]
contexto: UH-0001
automatizado: false
---

# AC-0004 — Link delivery stays within budget under load

## Scenario

```gherkin
Given 50 password reset requests per minute
When the system processes those requests
Then the 95th percentile time to hand off to the e-mail provider is at or under 60 seconds
```

## Expected evidence

Load test report with the measured 95th percentile.
