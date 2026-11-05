---
id: AC-0005
titulo: "Resposta identica para e-mail cadastrado ou nao"
status: aprovado
versao: 1
responsavel: "Equipe de Seguranca"
verifica: [REQ-0005]
contexto: UC-0001
automatizado: true
teste_ref: "tests/recuperacao_senha/test_enumeracao.py::test_resposta_identica"
---

# AC-0005 — Resposta identica para e-mail cadastrado ou nao

## Cenario

```gherkin
Dado dois e-mails, um cadastrado e outro nao cadastrado
Quando a redefinicao de senha e solicitada para cada um deles
Entao as respostas e os tempos de resposta sao indistinguiveis entre si
```
