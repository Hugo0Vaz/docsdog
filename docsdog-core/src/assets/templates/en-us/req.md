---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho(draft) | proposto(proposed) | aprovado(approved) | implementado(implemented) | verificado(verified) | rejeitado(rejected) | obsoleto(deprecated)
versao: 1
responsavel: "{{responsavel}}"
# prioridade: media # alta(high) | media(medium) | baixa(low) (optional)
# risco: medio # alto(high) | medio(medium) | baixo(low) (optional)
# dificuldade: nominal # facil(easy) | nominal(nominal) | dificil(hard) (optional)
# verificacao: teste # teste(test) | demonstracao(demonstration) | inspecao(inspection) | analise(analysis) (optional)
# tags: [] # list of strings (optional)
tipo: funcional # funcional(functional) | nao_funcional(non_functional)
# categoria: "" # required if tipo: nao_funcional (see spec §3.6); null/omitted if functional
# subtipo: "" # e.g. externa(external) | interna(internal), for the interface category (optional)
# escopo: local # local | global — required if non-functional (default: local)
origem: [] # UH/UC IDs (1..n) — where this requirement comes from
# deriva_de: [] # REQ IDs (optional)
# restringe: [] # REQ/UC IDs — required for a local-scope NFR
# depende_de: [] # REQ IDs (optional)
# conflita_com: [] # REQ IDs (optional, symmetric relation)
# metrica: # required if non-functional (alvo/target cannot be empty)
#   medida: "" # measure
#   alvo: "" # target
#   condicao: "" # condition
# decisoes: [] # ADR IDs that decide something about this requirement (optional)
---

# {{id}} — {{titulo}}

## Statement

<!--
Writing pattern (spec §5.2.4): [Condition] [Subject] shall [action] [object] [constraint].
Example: "When the submitted e-mail is registered, the system shall send a password
reset link within 60 seconds."
Use a single "shall" per statement (singular); avoid vague terms (fast, adequate,
flexible, etc.) — see `docsdog lint`.
-->

{Requirement statement.}

## Rationale

{Why this requirement exists — the problem it solves or the need it addresses.}

<!-- Optional. -->
## Notes

- {note}

<!--
Optional — quality checklist for a good requirement (spec §5.2.5). Check off what
has already been reviewed before approving.
-->
## Quality checklist (§5.2.5)

- [ ] Necessary
- [ ] Appropriate
- [ ] Unambiguous
- [ ] Complete
- [ ] Singular
- [ ] Feasible
- [ ] Verifiable
- [ ] Correct
- [ ] Conformant
