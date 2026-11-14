# Padrao de documentacao (gerado por `docsdog init`)

Este projeto documenta comportamento em artefatos Markdown versionados, rastreaveis
entre si, antes (ou junto) da implementacao. Baseado na ISO/IEC/IEEE 29148:2018.

## Tipos de artefato

| Pasta   | Prefixo | Artefato            |
|---------|---------|----------------------|
| `us/`   | US      | Historia de usuario |
| `uc/`   | UC      | Caso de uso          |
| `reqs/` | REQ     | Requisito (RF ou RNF) |
| `ac/`   | AC      | Criterio de aceite   |
| `adr/`  | ADR     | Decisao de arquitetura (extensao DocsDog) |

Cada arquivo e `PASTA/PREFIXO-NNNN[-slug].md`, com front matter YAML seguido do corpo
em Markdown. O `id` do front matter e a fonte da verdade e deve coincidir com o nome
do arquivo. IDs nunca sao reutilizados nem renumerados — um artefato descartado vira
`status: rejeitado`/`obsoleto`, o arquivo permanece.

## Relacoes

Cada relacao e declarada uma unica vez, no artefato mais concreto, apontando para o
mais abstrato; o inverso e sempre calculado (nunca escrito a mao):

- UC `historias` → US
- REQ `origem` → US/UC
- REQ `deriva_de` / `depende_de` / `conflita_com` → REQ
- REQ (RNF) `restringe` → REQ/UC
- AC `verifica` → REQ
- AC `contexto` → US/UC
- US/UC/REQ/AC `decisoes` → ADR (extensao DocsDog: qualquer artefato pode referenciar a
  decisao que o afeta)
- ADR `substitui` → ADR

## Fluxo de trabalho

1. `docsdog new us "titulo"` → `docsdog new uc "titulo" --historias US-0001` →
   `docsdog new req "titulo" --origem UC-0001` → `docsdog new ac "titulo" --verifica REQ-0001`.
2. `docsdog check --estrito` antes de commitar.
3. `docsdog trace` para atualizar `docs/TRACE.md` (nunca editado a mao).
4. Ao mudar um artefato, incremente `versao` e rode `docsdog impacto <ID>` para revisar
   o que foi afetado.

## Validacao

`docsdog check` aplica as regras R1-R14 (IDs validos e unicos, referencias existentes
e do tipo certo, REQ com origem e verificado por AC ativo, RNF com categoria/metrica/
restringe coerentes, US aprovada originando REQ, UC com historia, ciclos, secoes
obrigatorias, status consistente entre artefatos relacionados). `docsdog lint` revisa a
redacao dos requisitos (termos vagos, verbo normativo, singularidade).

Veja `docs/_templates/` para o front matter e as secoes esperadas de cada tipo.
