---
id: REQ-0005
titulo: "Do not reveal whether an e-mail is registered"
status: aprovado
versao: 1
responsavel: "Security Team"
tipo: nao_funcional
categoria: seguranca
escopo: local
origem: [UC-0001]
restringe: [UC-0001]
metrica:
  medida: "observable difference between the responses"
  alvo: "identical response and response time whether the e-mail is registered or not"
---

# REQ-0005 — Do not reveal whether an e-mail is registered

## Statement

When a password reset is requested, the system shall respond identically (message
and response time) whether the submitted e-mail is registered or not.

## Rationale

Prevents the reset flow from being used to discover which e-mails are registered on
the platform (user enumeration).
