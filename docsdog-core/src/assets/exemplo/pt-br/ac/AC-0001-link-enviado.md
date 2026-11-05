---
id: AC-0001
titulo: "Link de redefinicao e enviado ao e-mail cadastrado"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0001]
contexto: UC-0001
automatizado: true
teste_ref: "tests/recuperacao_senha/test_envio_link.py::test_link_enviado"
---

# AC-0001 — Link de redefinicao e enviado ao e-mail cadastrado

## Cenario

```gherkin
Dado que o usuario possui um e-mail cadastrado na plataforma
Quando ele solicita a redefinicao de senha informando esse e-mail
Entao o sistema envia um link de redefinicao de senha para esse e-mail
```
