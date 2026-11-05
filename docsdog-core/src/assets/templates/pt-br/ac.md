---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho | proposto | aprovado | implementado | verificado | rejeitado | obsoleto
versao: 1
responsavel: "{{responsavel}}"
# verificacao: teste # teste | demonstracao | inspecao | analise (opcional)
# tags: [] # lista de strings (opcional)
verifica: [] # IDs de REQ (1..n) — o(s) requisito(s) que este criterio verifica
# contexto: "" # um ID de UH ou UC (opcional)
automatizado: false
# teste_ref: "" # caminho ou ID do teste — obrigatorio se automatizado: true
---

# {{id}} — {{titulo}}

## Cenario

<!-- O bloco abaixo precisa conter pelo menos as palavras Dado, Quando e Entao. -->
```gherkin
Dado {uma pre-condicao}
Quando {uma acao e realizada}
Entao {o resultado esperado acontece}
```

<!-- Opcional. -->
## Dados de teste

- {dado de teste relevante}

<!-- Opcional. -->
## Evidencia esperada

{O que deve ser produzido/observado para considerar este criterio atendido (print, log, relatorio de teste, etc.).}
