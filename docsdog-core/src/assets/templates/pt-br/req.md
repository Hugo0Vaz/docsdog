---
id: "{{id}}"
titulo: "{{titulo}}"
status: rascunho # rascunho | proposto | aprovado | implementado | verificado | rejeitado | obsoleto
versao: 1
responsavel: "{{responsavel}}"
# prioridade: media # alta | media | baixa (opcional)
# risco: medio # alto | medio | baixo (opcional)
# dificuldade: nominal # facil | nominal | dificil (opcional)
# verificacao: teste # teste | demonstracao | inspecao | analise (opcional)
# tags: [] # lista de strings (opcional)
tipo: funcional # funcional | nao_funcional
# categoria: "" # obrigatoria se tipo: nao_funcional (ver §3.6); null/omitida se funcional
# subtipo: "" # ex.: externa | interna, para categoria interface (opcional)
# escopo: local # local | global — obrigatorio se nao_funcional (padrao: local)
origem: [] # IDs de US/UC (1..n) — de onde este requisito vem
# deriva_de: [] # IDs de REQ (opcional)
# restringe: [] # IDs de REQ/UC — obrigatorio para RNF de escopo local
# depende_de: [] # IDs de REQ (opcional)
# conflita_com: [] # IDs de REQ (opcional, relacao simetrica)
# metrica: # obrigatoria se nao_funcional (alvo nao pode ficar vazio)
#   medida: ""
#   alvo: ""
#   condicao: ""
# decisoes: [] # IDs de ADR que decidem algo sobre este requisito (opcional)
---

# {{id}} — {{titulo}}

## Enunciado

<!--
Orientacao de redacao (§5.2.4): [Condicao] [Sujeito] deve [acao] [objeto] [restricao].
Exemplo: "Quando o e-mail informado estiver cadastrado, o sistema deve enviar um link
de redefinicao de senha em ate 60 segundos."
Use um unico "deve" por enunciado (singular); evite termos vagos (rapido, adequado,
flexivel, etc.) — veja `docsdog lint`.
-->

{Enunciado do requisito.}

## Justificativa

{Por que este requisito existe — o problema que resolve ou a necessidade que atende.}

<!-- Opcional. -->
## Notas

- {nota}

<!--
Opcional — checklist das caracteristicas de um bom requisito (§5.2.5). Marque o que
ja foi revisado antes de aprovar.
-->
## Checklist de qualidade (§5.2.5)

- [ ] Necessario
- [ ] Apropriado
- [ ] Nao ambiguo
- [ ] Completo
- [ ] Singular
- [ ] Factivel
- [ ] Verificavel
- [ ] Correto
- [ ] Conforme
