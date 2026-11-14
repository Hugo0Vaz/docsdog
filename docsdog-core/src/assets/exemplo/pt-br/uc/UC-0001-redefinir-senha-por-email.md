---
id: UC-0001
titulo: "Redefinir senha por e-mail"
status: aprovado
versao: 1
responsavel: "Equipe de Produto"
atores:
  primario: "Usuario"
historias: [US-0001]
decisoes: [ADR-0001]
---

# UC-0001 — Redefinir senha por e-mail

## Pre-condicoes

Usuario possui um e-mail cadastrado na plataforma.

## Gatilho

Usuario seleciona "Esqueci minha senha" na tela de login.

## Fluxo principal

1. Usuario informa o e-mail cadastrado.
2. Sistema envia um link de redefinicao de senha para o e-mail informado.
3. Usuario acessa o link e define uma nova senha.
4. Sistema confirma a troca e encerra as sessoes ativas.

## Fluxos alternativos

- **1a. Usuario esquece tambem o e-mail cadastrado:**
  1. Sistema orienta o usuario a contatar o suporte.

## Excecoes

- **1a. E-mail informado nao esta cadastrado:** Sistema responde com a mesma mensagem
  de sucesso do passo 2, sem revelar se o e-mail existe (ver REQ-0005).
- **3a. Link expirado ou ja utilizado:** Sistema informa que o link nao e mais valido e
  oferece reenviar um novo.

## Pos-condicoes

Usuario tem uma nova senha ativa e todas as sessoes anteriores foram encerradas.
