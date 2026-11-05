---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho(draft) | proposto(proposed) | aprovado(approved) | implementado(implemented) | verificado(verified) | rejeitado(rejected) | obsoleto(deprecated)
versao: 1
responsavel: "{{responsavel}}"
# tags: [] # list of strings (optional)
# substitui: [] # ADR IDs this decision supersedes (optional)
# data_decisao: "" # YYYY-MM-DD (optional)
# decisores: [] # decision-makers, list of strings (optional)
# consultados: [] # consulted, list of strings (optional)
# informados: [] # informed, list of strings (optional)
---

# {{id}} — {{titulo}}

## Context and Problem Statement

{Describe the context and the problem — free form or as a question. Make the scope of
the decision explicit by listing the UH/UC/REQ/AC artifacts it affects via their
`decisoes` field.}

<!-- Optional. -->
## Decision Drivers

- {driver, e.g. a desired quality, a constraint, a force at play}

<!-- Optional. -->
## Considered Options

- {option 1}
- {option 2}

## Decision

Chosen option: "{option}", because {justification}.

<!-- Optional. -->
### Consequences

- Good, because {positive consequence}
- Bad, because {negative consequence}

<!-- Optional. -->
## More Information

{Links, additional evidence, or when/how this decision should be revisited.}
