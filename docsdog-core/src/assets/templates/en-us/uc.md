---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho(draft) | proposto(proposed) | aprovado(approved) | implementado(implemented) | verificado(verified) | rejeitado(rejected) | obsoleto(deprecated)
versao: 1
responsavel: "{{responsavel}}"
# prioridade: media # alta(high) | media(medium) | baixa(low) (optional)
# tags: [] # list of strings (optional)
atores:
  primario: "{primary actor}"
  # secundarios: [] # list of strings (optional)
historias: [] # US IDs (1..n) — the user story/stories this use case details
# decisoes: [] # ADR IDs that decide something about this use case (optional)
---

# {{id}} — {{titulo}}

## Preconditions

{What must be true before this use case can start (system state, permissions, data).}

## Trigger

{The event that starts this use case.}

## Main flow

1. {Actor} {action}.
2. System {reaction}.
3. ...

<!-- Optional: branches off the main flow (e.g. 3a, 3a1, 3b). -->
## Alternative flows

- **3a. {condition}:**
  1. {step}

<!-- Optional: failure cases and how the system reacts. -->
## Exceptions

- **{step}a. {error condition}:** {system reaction}

## Postconditions

{What is guaranteed true after the use case ends successfully.}
