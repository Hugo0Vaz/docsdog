---
id: ADR-0001
titulo: "Usar token assinado e de uso unico para o link de redefinicao"
status: aprovado
versao: 1
responsavel: "Equipe de Seguranca"
data_decisao: "2026-01-15"
decisores: [Equipe de Plataforma, Equipe de Seguranca]
---

# ADR-0001 — Usar token assinado e de uso unico para o link de redefinicao

## Contexto e Declaracao do Problema

O link de redefinicao de senha (UC-0001) precisa identificar a solicitacao de forma
segura, sem expor o e-mail do usuario na URL e sem permitir reuso apos a primeira
utilizacao ou apos a janela de expiracao definida em REQ-0003.

## Opcoes Consideradas

- Token aleatorio opaco armazenado em banco, com `id` + expiracao.
- JWT assinado contendo o `id` da conta e a expiracao, validado sem consulta ao banco.

## Decisao

Opcao escolhida: "JWT assinado", porque permite validar a expiracao sem consulta
adicional ao banco e simplifica a invalidacao apos o primeiro uso (basta registrar o
`jti` ja utilizado).

### Consequencias

- Boa, porque reduz uma consulta ao banco no caminho critico de validacao do link.
- Ruim, porque exige um mecanismo (ainda que simples) para registrar tokens ja usados
  e impedir reuso antes da expiracao.

## Mais Informacoes

Afeta diretamente REQ-0003 (expiracao e uso unico) e o fluxo descrito em UC-0001.
