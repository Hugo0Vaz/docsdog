---
id: REQ-0005
titulo: "Nao revelar se o e-mail esta cadastrado"
status: aprovado
versao: 1
responsavel: "Equipe de Seguranca"
tipo: nao_funcional
categoria: seguranca
escopo: local
origem: [UC-0001]
restringe: [UC-0001]
metrica:
  medida: "diferenca observavel entre as respostas"
  alvo: "resposta e tempo de resposta identicos para e-mail cadastrado ou nao"
---

# REQ-0005 — Nao revelar se o e-mail esta cadastrado

## Enunciado

Ao solicitar a redefinicao de senha, o sistema deve responder de forma identica
(mensagem e tempo de resposta) estando o e-mail informado cadastrado ou nao.

## Justificativa

Evita que o fluxo de redefinicao seja usado para descobrir quais e-mails estao
cadastrados na plataforma (enumeracao de usuarios).
