---
id: AC-0002
titulo: "Nova senha e definida e sessoes sao encerradas"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0002]
contexto: UC-0001
automatizado: true
teste_ref: "tests/recuperacao_senha/test_definir_nova_senha.py::test_sessoes_encerradas"
---

# AC-0002 — Nova senha e definida e sessoes sao encerradas

## Cenario

```gherkin
Dado que o usuario acessou um link de redefinicao valido
Quando ele informa uma nova senha
Entao o sistema atualiza a senha da conta e encerra todas as sessoes ativas
```
