---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho | proposto | aprovado | implementado | verificado | rejeitado | obsoleto
versao: 1
responsavel: "{{responsavel}}"
# prioridade: media # alta | media | baixa (opcional)
# tags: [] # lista de strings (opcional)
atores:
  primario: "{ator principal}"
  # secundarios: [] # lista de strings (opcional)
historias: [] # IDs de UH (1..n) — a(s) historia(s) que este caso de uso detalha
# decisoes: [] # IDs de ADR que decidem algo sobre este caso de uso (opcional)
---

# {{id}} — {{titulo}}

## Pre-condicoes

{O que precisa ser verdade antes deste caso de uso comecar (estado do sistema, permissoes, dados).}

## Gatilho

{O evento que inicia este caso de uso.}

## Fluxo principal

1. {Ator} {acao}.
2. Sistema {reacao}.
3. ...

<!-- Opcional: ramificacoes do fluxo principal (ex.: 3a, 3a1, 3b). -->
## Fluxos alternativos

- **3a. {condicao}:**
  1. {passo}

<!-- Opcional: casos de falha e como o sistema reage. -->
## Excecoes

- **{passo}a. {condicao de erro}:** {reacao do sistema}

## Pos-condicoes

{O que fica garantido verdadeiro apos o caso de uso terminar com sucesso.}
