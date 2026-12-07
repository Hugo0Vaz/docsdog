# DocsDog CLI

`docsdog` cria, valida e rastreia um padrão de documentação *spec-driven*
baseado na ISO/IEC/IEEE 29148:2018: Histórias de Usuário (US), Casos de Uso
(UC), Requisitos (REQ) e Critérios de Aceite (AC), além de Decisões de
Arquitetura (ADR, extensão DocsDog) — todos em Markdown com front matter YAML,
versionados junto com o código.

A lógica de domínio (modelo, carregamento, validação, rastreamento, geração)
vive em `docsdog-core`, uma biblioteca separada deste binário para que outros
front-ends (ex.: uma futura GUI) possam reutilizá-la.

## Instalação

```bash
cargo install --path docsdog-cli
```

Binários pré-compilados para Linux (x86_64, aarch64, musl), macOS (x86_64,
aarch64) e Windows (x86_64) são publicados em cada release (veja
`.github/workflows/release.yml`).

## Quick start

```bash
# Cria docs/ com o padrão, os templates e (opcionalmente) o exemplo de referência
docsdog init --exemplo

# Cria artefatos encadeados
docsdog new us "Recuperar acesso apos esquecer a senha"
docsdog new uc "Redefinir senha por e-mail" --historias US-0001
docsdog new req "Enviar link de redefinicao" --origem UC-0001
docsdog new ac "Link enviado com sucesso" --verifica REQ-0001

# Valida tudo
docsdog check --estrito

# Gera docs/TRACE.md (rastreabilidade + cobertura)
docsdog trace
```

## Estrutura gerada em `docs/`

```
docs/
├── README.md          # o padrao (explicação dos tipos/relações, gerado por init)
├── DECISOES.md         # decisões tomadas ao adotar o padrão neste projeto
├── TRACE.md            # GERADO por `docsdog trace` — nunca editado a mão
├── _templates/{US,UC,REQ,AC,ADR}.md
├── us/US-0001-slug.md
├── uc/UC-0001-slug.md
├── reqs/REQ-0001-slug.md
├── ac/AC-0001-slug.md
└── adr/ADR-0001-slug.md
```

## Modelo de artefatos

| Pasta   | Prefixo | Artefato              |
|---------|---------|------------------------|
| `us/`   | `US`    | História de usuário   |
| `uc/`   | `UC`    | Caso de uso            |
| `reqs/` | `REQ`   | Requisito (RF ou RNF) |
| `ac/`   | `AC`    | Critério de aceite    |
| `adr/`  | `ADR`   | Decisão de arquitetura (extensão DocsDog) |

Cada arquivo é `PASTA/PREFIXO-NNNN[-slug].md`. O `id` do front matter é a
fonte da verdade e deve coincidir com o início do nome do arquivo. IDs nunca
são reutilizados nem renumerados.

Relações são declaradas uma única vez, no artefato mais concreto, apontando
para o mais abstrato; o inverso é sempre calculado:

| Campo          | Em             | Destino        | Inverso calculado  |
|----------------|----------------|----------------|---------------------|
| `historias`    | UC             | US             | `detalhada_por`     |
| `origem`       | REQ            | US, UC         | `origina`           |
| `deriva_de`    | REQ            | REQ            | `derivados`         |
| `restringe`    | REQ (RNF)      | REQ (RF), UC   | `restringido_por`   |
| `depende_de`   | REQ            | REQ            | `dependentes`       |
| `conflita_com` | REQ            | REQ (simétrico)| `conflita_com`      |
| `verifica`     | AC             | REQ            | `verificado_por`    |
| `contexto`     | AC             | US, UC         | `contextualiza`     |
| `decisoes`     | US, UC, REQ, AC| ADR            | `decide_sobre`      |
| `substitui`    | ADR            | ADR            | `substituida_por`   |

**Importante**: chaves de front matter e valores de enum (`status`, `tipo`,
`categoria`, `prioridade`, etc.) são sempre os tokens em português definidos
pelo schema, **independente do idioma escolhido** — isso é o que garante um
único schema/validação para os dois idiomas. O que muda com `--lang` é a
prosa: comentários dos templates, `docs/README.md` gerado e o conteúdo do
exemplo de referência.

## Referência de comandos

Opções globais: `--root <dir>` (padrão: procura `docs/` subindo a partir do
diretório atual), `--formato texto|json` (em `check`, `trace --stdout`,
`impacto`, `mostrar`, `scan`), `--sem-cor` (também respeita `NO_COLOR`).

### `docsdog init [--forcar] [--exemplo] [--lang pt-br|en-us]`

Cria `docs/` com o padrão, `DECISOES.md`, os templates em `_templates/` e,
com `--exemplo`, um domínio de referência completo (recuperação de senha,
13 artefatos, 0 erros/avisos em `check --estrito`). Não sobrescreve arquivos
existentes, a menos que `--forcar` seja passado. `--lang` define o idioma da
prosa gerada (padrão: `idioma` em `docs/.spec.yaml`, senão `pt-br`).

### `docsdog new <us|uc|req|ac|adr> "<titulo>" [opções]`

Calcula o próximo ID livre, gera o slug a partir do título, e cria o arquivo.
Opções que preenchem relações (`--origem`, `--historias`, `--restringe`,
`--deriva-de`, `--depende-de`, `--conflita-com`, `--verifica`, `--contexto`,
`--decisoes`, `--substitui`, todas aceitando listas separadas por vírgula)
são validadas contra os artefatos existentes **antes** de o arquivo ser
criado — uma referência inválida aborta com código 1 e nada é gravado.
`--nf <categoria>` marca um REQ como `tipo: nao_funcional` com a categoria
dada. `--responsavel` usa `git config user.name` quando omitido.

### `docsdog next <us|uc|req|ac|adr>`

Imprime o próximo ID livre para o tipo.

### `docsdog check [--estrito]`

Executa as regras R1–R14 (§4.2 da especificação): identificação e unicidade
de ID, referências válidas e do tipo certo, REQ com origem e verificado por
AC ativo, RNF com categoria/métrica/`restringe` coerentes, US aprovada
originando REQ, UC com história, nada referenciando um artefato inativo sem
aviso, RF sem `restringe`/`categoria`, campo desconhecido, ciclos em
`deriva_de`/`depende_de`/`substitui`, seções obrigatórias do corpo
presentes, e consistência de status entre artefatos relacionados.
`--estrito` trata avisos como erros.

Códigos de saída: `0` sucesso, `1` erro de validação, `2` uso incorreto, `3`
erro de I/O ou YAML (um arquivo com YAML inválido não impede a validação dos
demais).

### `docsdog trace [--stdout] [--verificar]`

Gera `docs/TRACE.md`: a cadeia US→UC→REQ→AC, uma tabela de requisitos, RNF
agrupados por categoria, indicadores de cobertura (% de REQ ativos com AC,
% de AC automatizados, % de REQ por status) e a lista de órfãos (violações
de R3/R4/R7/R8). Saída determinística: rodar duas vezes sem mudanças não
altera o arquivo. `--verificar` falha (código 1) se o arquivo estiver
desatualizado — use isso no CI.

### `docsdog impacto <ID> [--montante]`

Lista o fecho transitivo a jusante do artefato (o que pode ser afetado se
ele mudar), agrupado por tipo. `--montante` lista o fecho a montante (de
onde ele vem).

### `docsdog grafo [ID]`

Emite um `flowchart LR` Mermaid de todo o conjunto, ou do subgrafo
(montante + jusante) de um ID.

### `docsdog mostrar <ID>`

Imprime atributos, relações diretas e relações inversas do artefato.

### `docsdog lint`

Revisa a seção `## Enunciado`/`## Statement` dos REQ: termos vagos
(configuráveis), ausência de verbo normativo (`deve`/`deveria`/`irá`), mais
de um `deve` (singularidade), e RNF sem número no enunciado nem na métrica.

### `docsdog fmt [--verificar]`

Normaliza o front matter: ordem canônica das chaves, listas em formato flow
(`[A, B]`), itens de lista ordenados. O corpo nunca é alterado.
`--verificar` só reporta o que seria mudado.

### `docsdog schema --saida <dir>`

Gera os JSON Schemas de cada tipo (derivados de `docsdog-core` via
`schemars`) em `<dir>/<PREFIXO>.schema.json` — use-os em editores (ex.: a
extensão YAML do VS Code). Os schemas versionados em `schemas/` devem ser
regenerados sempre que o modelo mudar; o CI falha se divergirem.

### `docsdog scan <arquivo.json>... [--estrito]`

Cruza um ou mais **scan documents** do CoreSPT (`docsdog-spec/`:
`scan.schema.json`/`relationship.schema.json`) com os artefatos de
`docs/`. Um scan document é uma lista de relações
`source -> predicate -> target` extraídas de código-fonte por uma
ferramenta externa, por linguagem (ex.: `docsdog-php`); `docsdog scan`
não varre código-fonte — só consome o JSON já produzido.

Só quatro kinds do namespace `docsdog:` têm equivalente no padrão SDD e
são cruzados contra `docs/`; os demais (event, rule, api, command,
query, aggregate, entity, database/table/view/index, queue/topic/
bucket/lambda, rfc/iso/soc2) e qualquer namespace externo (`jira:`,
`github:`, etc.) são ignorados sem erro, como a própria especificação
exige:

| kind CoreSPT  | Tipo SDD |
|---|---|
| `usecase`     | `UC`  |
| `requirement` | `REQ` |
| `adr`         | `ADR` |
| `userstory`   | `US`  |

`AC` fica fora deste cruzamento — o vínculo código↔teste de aceite
continua só por `AC.teste_ref`.

Regras (diagnósticos no mesmo formato de `check`):

- **RC1** (erro): relação malformada, ou `source`/`predicate`/`target`
  fora do formato do `relationship.schema.json`.
- **RC2** (erro): `target` em `docsdog:<kind>:<id>` com kind mapeado,
  mas `id` fora do formato `PREFIXO-NNNN` esperado (ou target
  incompleto).
- **RC3** (erro): `id` no formato certo, mas que não existe em `docs/`.
- **RC4** (aviso): artefato ativo de um dos quatro tipos mapeados sem
  nenhuma relação de código apontando pra ele **neste conjunto de
  scans** — passe todos os scan documents do projeto numa única
  chamada para esse aviso ser significativo.

Códigos de saída: os mesmos de `check` (`0`/`1`/`2`/`3`). `--estrito`
trata avisos (RC4) como erros.

## `docs/.spec.yaml` (opcional)

```yaml
categorias_extras: [acessibilidade]
termos_vagos_extras: [turbo]
idioma: pt-br   # ou en-us — padrao de `init`/`new` quando --lang nao e passado
ignorar:
  - id: REQ-0099
    regra: R5
# Registro project-wide, mantido pelo docsdog: ao salvar/criar um artefato com
# um valor novo, ele é incluído aqui (e vira opção nos formulários).
pessoas: ["Ana"]   # responsavel, stakeholders, decisores, consultados, informados, atores
epicos: ["Login"]  # epico
tags: ["auth"]     # tags
```

Ao incluir valores, o docsdog reescreve `pessoas`/`epicos`/`tags` em estilo de bloco; os comentários
dentro dessas listas não são preservados (o resto do arquivo permanece como está).

## Integração contínua

Exemplo de workflow para projetos que adotam o padrão (baixa o binário da
release e valida PRs que tocam `docs/`):

```yaml
name: docs

on:
  pull_request:
    paths: ["docs/**"]

jobs:
  docsdog:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Instala o docsdog
        run: |
          curl -sSL -o docsdog.tar.gz \
            https://github.com/Hugo0Vaz/docsdog/releases/latest/download/docsdog-x86_64-unknown-linux-gnu.tar.gz
          tar xzf docsdog.tar.gz
          sudo mv docsdog /usr/local/bin/
      - run: docsdog check --estrito
      - run: docsdog trace --verificar
```

Hooks de `pre-commit` prontos estão em `.pre-commit-hooks.yaml` (`docsdog-check`,
`docsdog-fmt`).

## Saída JSON

`--formato json` em `check`, `impacto`, `mostrar` e `scan` produz JSON estável:

- `check`: `{"artefatos": N, "diagnosticos": [{"nivel","regra","arquivo","linha","mensagem","dica"}]}`.
- `impacto`: `{"id", "direcao": "montante"|"jusante", "artefatos": {"US": [...], "UC": [...], ...}}`.
- `trace --stdout --formato json`: `"<conteudo markdown de TRACE.md como string>"`.
- `scan`: `{"relacionamentos": N, "diagnosticos": [{"nivel","regra","arquivo","linha","mensagem","dica"}]}`.

## Desenvolvimento

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo bench -p docsdog-cli --bench check   # T-29: check em 2000 artefatos <= 500ms
```
