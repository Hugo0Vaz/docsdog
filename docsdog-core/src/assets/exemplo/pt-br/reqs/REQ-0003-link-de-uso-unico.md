---
id: REQ-0003
titulo: "Link de redefinicao de uso unico e com expiracao"
status: aprovado
versao: 1
responsavel: "Equipe de Seguranca"
tipo: nao_funcional
categoria: seguranca
escopo: local
origem: [UC-0001]
restringe: [REQ-0001, REQ-0002]
metrica:
  medida: "janela de validade do link"
  alvo: "expira em ate 30 minutos apos o envio e e invalidado apos o primeiro uso"
decisoes: [ADR-0001]
---

# REQ-0003 — Link de redefinicao de uso unico e com expiracao

## Enunciado

O link de redefinicao de senha deve expirar em ate 30 minutos apos o envio e deve se
tornar invalido apos o primeiro uso.

## Justificativa

Reduz a janela de exposicao caso o link seja interceptado ou vaze, e impede reuso por
terceiros.
