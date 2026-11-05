---
id: AC-0003
titulo: "Link expira apos 30 minutos"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0003]
contexto: UC-0001
automatizado: true
teste_ref: "tests/recuperacao_senha/test_expiracao_link.py::test_link_expira"
---

# AC-0003 — Link expira apos 30 minutos

## Cenario

```gherkin
Dado um link de redefinicao emitido ha mais de 30 minutos
Quando o usuario tenta acessa-lo
Entao o sistema recusa o link e informa que ele nao e mais valido
```
