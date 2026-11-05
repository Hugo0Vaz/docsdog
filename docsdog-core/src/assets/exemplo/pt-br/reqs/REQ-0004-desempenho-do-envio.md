---
id: REQ-0004
titulo: "Desempenho do envio do link de redefinicao"
status: aprovado
versao: 1
responsavel: "Equipe de Plataforma"
verificacao: analise
tipo: nao_funcional
categoria: desempenho
escopo: local
origem: [UH-0001]
restringe: [REQ-0001]
metrica:
  medida: "tempo entre a solicitacao e o envio ao provedor de e-mail"
  alvo: "p95 menor ou igual a 60 segundos, suportando 50 solicitacoes por minuto"
---

# REQ-0004 — Desempenho do envio do link de redefinicao

## Enunciado

O sistema deve encaminhar o e-mail de redefinicao ao provedor de envio em ate 60
segundos (p95), suportando pelo menos 50 solicitacoes por minuto.

## Justificativa

Um envio lento aumenta a frustracao do usuario e o risco de ele abandonar o fluxo de
recuperacao de senha.
