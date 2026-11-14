---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho | proposto | aprovado | implementado | verificado | rejeitado | obsoleto
versao: 1
responsavel: "{{responsavel}}"
# tags: [] # lista de strings (opcional)
# substitui: [] # IDs de ADR que esta decisao substitui (opcional)
# data_decisao: "" # AAAA-MM-DD (opcional)
# decisores: [] # lista de strings (opcional)
# consultados: [] # lista de strings (opcional)
# informados: [] # lista de strings (opcional)
---

# {{id}} — {{titulo}}

## Contexto e Declaracao do Problema

{Descreva o contexto e o problema — em formato livre ou como uma pergunta. Torne o
escopo da decisao explicito, apontando os artefatos (US/UC/REQ/AC) que ela afeta no
campo `decisoes` de cada um.}

<!-- Opcional. -->
## Motivadores da Decisao

- {motivador, ex.: uma qualidade desejada, uma restricao, uma forca em jogo}

<!-- Opcional. -->
## Opcoes Consideradas

- {opcao 1}
- {opcao 2}

## Decisao

Opcao escolhida: "{opcao}", porque {justificativa}.

<!-- Opcional. -->
### Consequencias

- Boa, porque {consequencia positiva}
- Ruim, porque {consequencia negativa}

<!-- Opcional. -->
## Mais Informacoes

{Links, evidencias adicionais, ou quando/como esta decisao deve ser revisitada.}
