---
id: AC-0004
titulo: "Envio do link ocorre dentro do prazo sob carga"
status: aprovado
versao: 1
responsavel: "QA"
verifica: [REQ-0004]
contexto: US-0001
automatizado: false
---

# AC-0004 — Envio do link ocorre dentro do prazo sob carga

## Cenario

```gherkin
Dado 50 solicitacoes de redefinicao de senha por minuto
Quando o sistema processa essas solicitacoes
Entao o percentil 95 do tempo ate o envio ao provedor de e-mail e menor ou igual a 60 segundos
```

## Evidencia esperada

Relatorio do teste de carga com o percentil 95 medido.
