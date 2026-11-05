---
id: REQ-0002
titulo: "Definir nova senha a partir do link"
status: aprovado
versao: 1
responsavel: "Equipe de Produto"
tipo: funcional
origem: [UC-0001]
depende_de: [REQ-0001]
---

# REQ-0002 — Definir nova senha a partir do link

## Enunciado

Quando o usuario acessar um link de redefinicao valido e informar uma nova senha, o
sistema deve atualizar a senha da conta e encerrar todas as sessoes ativas dessa
conta.

## Justificativa

Garante que a nova senha substitua a antiga de forma consistente e que sessoes
potencialmente comprometidas sejam encerradas.
