---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho(draft) | proposto(proposed) | aprovado(approved) | implementado(implemented) | verificado(verified) | rejeitado(rejected) | obsoleto(deprecated)
versao: 1
responsavel: "{{responsavel}}"
# verificacao: teste # teste(test) | demonstracao(demonstration) | inspecao(inspection) | analise(analysis) (optional)
# tags: [] # list of strings (optional)
verifica: [] # REQ IDs (1..n) — the requirement(s) this criterion verifies
# contexto: "" # a UH or UC ID (optional)
automatizado: false
# teste_ref: "" # test path or ID — required if automatizado: true
---

# {{id}} — {{titulo}}

## Scenario

<!-- The block below must contain at least the words Given, When and Then. -->
```gherkin
Given {a precondition}
When {an action is performed}
Then {the expected outcome happens}
```

<!-- Optional. -->
## Test data

- {relevant test data}

<!-- Optional. -->
## Expected evidence

{What must be produced/observed to consider this criterion met (screenshot, log, test report, etc.).}
