---
id: REQ-0004
titulo: "Performance of the reset link delivery"
status: aprovado
versao: 1
responsavel: "Platform Team"
verificacao: analise
tipo: nao_funcional
categoria: desempenho
escopo: local
origem: [UH-0001]
restringe: [REQ-0001]
metrica:
  medida: "time between the request and the hand-off to the e-mail provider"
  alvo: "p95 at or under 60 seconds, sustaining 50 requests per minute"
---

# REQ-0004 — Performance of the reset link delivery

## Statement

The system shall hand off the reset e-mail to the delivery provider within 60
seconds (p95), sustaining at least 50 requests per minute.

## Rationale

A slow delivery increases user frustration and the risk of abandoning the recovery
flow.
