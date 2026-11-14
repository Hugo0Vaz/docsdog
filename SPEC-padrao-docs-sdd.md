# SPEC — Padrão de documentação para Spec-Driven Development e ferramentas auxiliares

> **Destinatário:** agente de desenvolvimento (LLM) ou desenvolvedor.
> **Objetivo deste documento:** permitir implementar, sem consultas adicionais, (1) o padrão de documentação `docs/` e (2) a CLI `spec` que cria, valida e rastreia os artefatos.
> **Base normativa:** ISO/IEC/IEEE 29148:2018. Cláusulas citadas como `§x.y`.
> **Idioma:** conteúdo, chaves YAML e mensagens da CLI em **português, sem acentos nas chaves**.

---

## 0. Instruções ao agente

1. Leia a especificação inteira antes de escrever código.
2. Siga a ordem de entrega da §10. Ao final de cada marco, rode os testes e o `spec check` no exemplo.
3. Os requisitos têm ID (`T-xx` para a ferramenta, `P-xx` para o padrão). Referencie os IDs em commits e nomes de teste (`fn t07_...`, `fn ca04_...`).
4. Onde esta spec disser **DEVE**, é obrigatório; **DEVERIA**, é recomendado; **PODE**, é opcional.
5. Não invente campos, categorias ou regras além das listadas. Se algo for ambíguo, escolha a opção mais simples, registre-a em `docs/DECISOES.md` e siga em frente.
6. **Fora de escopo:** interface web, banco de dados, integração com Jira/Azure DevOps, geração de código a partir das specs.

---

## 1. Contexto

A equipe adota spec-driven development: o comportamento do software é descrito em artefatos versionados em Markdown antes da implementação, e agentes de IA e pessoas implementam a partir deles. Os artefatos precisam ser:

- legíveis por humanos (Markdown);
- legíveis por máquina (front matter YAML);
- rastreáveis entre si (história → caso de uso → requisito → critério de aceite);
- validáveis automaticamente no CI.

---

## 2. Estrutura do repositório a entregar

```
.
├── docs/
│   ├── README.md               # o padrão (gerado a partir da §3–§6 desta spec)
│   ├── TRACE.md                # GERADO por `spec trace` — nunca editado à mão
│   ├── DECISOES.md             # decisões tomadas pelo agente durante a implementação
│   ├── _templates/{US,UC,REQ,AC}.md
│   ├── us/US-0001-<slug>.md
│   ├── uc/UC-0001-<slug>.md
│   ├── reqs/REQ-0001-<slug>.md
│   └── ac/AC-0001-<slug>.md
├── Cargo.toml                  # crate binário `spec` (edition 2021)
├── src/
│   ├── main.rs                 # entrada; só chama `cli::run()` e mapeia o código de saída
│   ├── cli.rs                  # definição dos comandos (clap derive)
│   ├── modelo.rs               # tipos do domínio, enums, tabela de relações (fonte única)
│   ├── carregar.rs             # varredura de docs/, split do front matter, parse YAML com posições
│   ├── validar.rs              # regras R1–R14 → Vec<Diagnostico>
│   ├── rastrear.rs             # índice de inversos, fecho transitivo, ciclos
│   ├── relatorio.rs            # TRACE.md, saída texto/JSON, Mermaid
│   ├── criar.rs                # init / new / next / slug
│   ├── lint.rs                 # linguagem de requisitos
│   ├── fmt.rs                  # normalização do front matter
│   ├── config.rs               # docs/.spec.yaml
│   └── assets/                 # templates, README do padrão e exemplo, embutidos com include_str!
├── schemas/{US,UC,REQ,AC}.schema.json   # GERADOS por `spec schema` (schemars); verificados no CI
├── tests/
│   ├── fixtures/{valido,invalido_*}/docs/...
│   ├── cli.rs                  # testes de ponta a ponta (assert_cmd)
│   └── snapshots/              # insta
├── benches/check.rs            # criterion, 2.000 artefatos
├── .pre-commit-hooks.yaml
├── .github/workflows/{ci.yml,release.yml}
├── AGENTS.md                   # instruções para agentes que vão USAR o padrão
└── README.md                   # instalação e uso da CLI
```

---

## 3. Padrão de documentação

### 3.1 Tipos de artefato

| Pasta   | Prefixo | Artefato              | Papel na 29148                                   |
|---------|---------|-----------------------|--------------------------------------------------|
| `us/`   | `US`    | História de usuário   | Necessidade de stakeholder (StRS, §9.4.15)       |
| `uc/`   | `UC`    | Caso de uso           | Cenário operacional (§9.4.17, Anexo A)           |
| `reqs/` | `REQ`   | Requisito (RF ou RNF) | Requisito de sistema/software (§9.5, §9.6)       |
| `ac/`   | `AC`    | Critério de aceite    | Verificação (§6.5.2.2, §9.6.19)                  |

### 3.2 Identificação (P-01 a P-04)

- **P-01** O ID tem formato `^(US|UC|REQ|AC)-\d{4}$`, com o prefixo correspondente à pasta.
- **P-02** O nome do arquivo DEVE começar pelo ID; o sufixo `-<slug>` é opcional (`[a-z0-9-]+`).
- **P-03** O campo `id` do YAML é a fonte da verdade e DEVE coincidir com o nome do arquivo.
- **P-04** Um ID nunca é alterado nem reutilizado (§5.2.8.2). Artefato descartado recebe `status: obsoleto` ou `rejeitado` e o arquivo permanece.

### 3.3 Formato do arquivo

```markdown
---
<front matter YAML>
---

# <ID> — <titulo>

<corpo com as seções obrigatórias do tipo>
```

### 3.4 Atributos comuns (§5.2.8.2)

| Campo         | Tipo / valores                                                                          | US | UC | REQ | AC |
|---------------|-----------------------------------------------------------------------------------------|----|----|-----|----|
| `id`          | string (P-01)                                                                           | O  | O  | O   | O  |
| `titulo`      | string não vazia                                                                        | O  | O  | O   | O  |
| `status`      | `rascunho`, `proposto`, `aprovado`, `implementado`, `verificado`, `rejeitado`, `obsoleto` | O  | O  | O   | O  |
| `versao`      | inteiro ≥ 1                                                                              | O  | O  | O   | O  |
| `responsavel` | string                                                                                   | O  | O  | O   | O  |
| `prioridade`  | `alta`, `media`, `baixa`                                                                 | P  | P  | P   | –  |
| `risco`       | `alto`, `medio`, `baixo`                                                                 | –  | –  | P   | –  |
| `dificuldade` | `facil`, `nominal`, `dificil`                                                            | –  | –  | P   | –  |
| `verificacao` | `teste`, `demonstracao`, `inspecao`, `analise` (§6.5.2.2)                                | –  | –  | P   | P  |
| `tags`        | lista de strings                                                                         | P  | P  | P   | P  |

O = obrigatório · P = opcional · – = não se aplica (presença gera aviso).

Status `rejeitado` e `obsoleto` são **inativos**; os demais, **ativos**.

### 3.5 Campos específicos por tipo

**US**

| Campo          | Tipo            | Obrig. |
|----------------|-----------------|--------|
| `stakeholders` | lista de string | P      |
| `epico`        | string          | P      |

Seções do corpo: `Como/quero/para` (três linhas em negrito), `## Contexto`, `## Fora de escopo` (P), `## Notas` (P).

**UC**

| Campo                | Tipo                   | Obrig. |
|----------------------|------------------------|--------|
| `atores.primario`    | string                 | O      |
| `atores.secundarios` | lista de string        | P      |
| `historias`          | lista de IDs US (1..n) | O      |

Seções obrigatórias: `## Pré-condições`, `## Gatilho`, `## Fluxo principal`, `## Pós-condições`. Opcionais: `## Fluxos alternativos`, `## Exceções`.

**REQ**

| Campo          | Tipo                                  | Obrig.                   |
|----------------|---------------------------------------|--------------------------|
| `tipo`         | `funcional`, `nao_funcional`          | O                        |
| `categoria`    | ver §3.6                              | O se `nao_funcional`; null se `funcional` |
| `subtipo`      | string (ex.: `externa`/`interna` para interface) | P             |
| `escopo`       | `local`, `global`                     | O se `nao_funcional` (padrão `local`) |
| `origem`       | lista de IDs US/UC (1..n)             | O                        |
| `deriva_de`    | lista de IDs REQ                      | P                        |
| `restringe`    | lista de IDs REQ/UC                   | só RNF                   |
| `depende_de`   | lista de IDs REQ                      | P                        |
| `conflita_com` | lista de IDs REQ                      | P                        |
| `metrica`      | objeto `{medida, alvo, condicao}`     | O se `nao_funcional` (`alvo` não vazio) |

Seções obrigatórias: `## Enunciado`, `## Justificativa`. Opcionais: `## Notas`, `## Checklist de qualidade (§5.2.5)`.

**AC**

| Campo          | Tipo                         | Obrig. |
|----------------|------------------------------|--------|
| `verifica`     | lista de IDs REQ (1..n)      | O      |
| `contexto`     | um ID US ou UC               | P      |
| `automatizado` | bool                         | P (padrão false) |
| `teste_ref`    | string (caminho/ID do teste) | O se `automatizado: true` |

Seções obrigatórias: `## Cenário` contendo um bloco ```` ```gherkin ```` com ao menos as palavras `Dado`, `Quando` e `Então`. Opcionais: `## Dados de teste`, `## Evidência esperada`.

### 3.6 Categorias de requisito não funcional (§5.2.8.3, §9.5, §9.6)

| `categoria`               | Cláusulas                 |
|---------------------------|---------------------------|
| `desempenho`              | §5.2.8.3, §9.5.7, §9.6.14 |
| `usabilidade`             | §5.2.8.3, §9.5.6, §9.6.13 |
| `fatores_humanos`         | §5.2.8.3, §6.3.3.4        |
| `interface`               | §5.2.8.3, §9.5.8, §9.6.11 |
| `operacao`                | §9.5.9                    |
| `modos_estados`           | §9.5.10                   |
| `caracteristicas_fisicas` | §9.5.11                   |
| `condicoes_ambientais`    | §9.5.12                   |
| `seguranca`               | §9.5.13, §9.6.18 c        |
| `gestao_informacao`       | §9.5.14, §9.6.15          |
| `politica_regulacao`      | §9.5.15                   |
| `conformidade_normas`     | §9.6.17                   |
| `restricao_projeto`       | §9.6.16, §9.4.19          |
| `processo`                | §5.2.8.3                  |
| `sustentacao_ciclo_vida`  | §9.5.16                   |
| `embalagem_transporte`    | §9.5.17, §9.6.20 d        |
| `confiabilidade`          | §9.6.18 a                 |
| `disponibilidade`         | §9.6.18 b                 |
| `manutenibilidade`        | §9.6.18 d, §5.2.8.3       |
| `portabilidade`           | §9.6.18 e, §5.2.8.3       |
| `reusabilidade`           | §5.2.8.3                  |
| `flexibilidade`           | §5.2.8.3                  |
| `transportabilidade`      | §5.2.8.3                  |
| `sobrevivencia`           | §5.2.8.3                  |

A lista DEVE ficar em um único lugar (`modelo.rs`) e PODE ser estendida por configuração (§5.9). Como categorias extras vêm de configuração, `categoria` é representada como `String` validada contra o conjunto (nativas + extras), não como enum fechado.

---

## 4. Modelo de relações

### 4.1 Regra de direção

Cada relação é declarada **uma única vez, no artefato a jusante** (mais concreto), apontando para o artefato a montante. Os inversos são **calculados** e nunca escritos à mão.

| Campo          | Em  | Destinos permitidos | Card. | Inverso calculado  |
|----------------|-----|---------------------|-------|--------------------|
| `historias`    | UC  | US                  | 1..n  | `detalhada_por`    |
| `origem`       | REQ | US, UC              | 1..n  | `origina`          |
| `deriva_de`    | REQ | REQ                 | 0..n  | `derivados`        |
| `restringe`    | REQ (RNF) | REQ (RF), UC  | 0..n  | `restringido_por`  |
| `depende_de`   | REQ | REQ                 | 0..n  | `dependentes`      |
| `conflita_com` | REQ | REQ                 | 0..n  | `conflita_com` (simétrico) |
| `verifica`     | AC  | REQ                 | 1..n  | `verificado_por`   |
| `contexto`     | AC  | US, UC              | 0..1  | `contextualiza`    |

```mermaid
erDiagram
    US  ||--o{ UC  : "historias"
    US  ||--o{ REQ : "origem"
    UC  ||--o{ REQ : "origem"
    REQ ||--o{ REQ : "deriva_de / depende_de / conflita_com"
    REQ ||--o{ REQ : "restringe (RNF -> RF)"
    UC  ||--o{ REQ : "restringe (RNF -> UC)"
    REQ ||--|{ AC  : "verifica"
    US  ||--o{ AC  : "contexto"
    UC  ||--o{ AC  : "contexto"
```

### 4.2 Regras de consistência (validadas por `spec check`)

| #   | Regra                                                                                            | Nível | Base |
|-----|--------------------------------------------------------------------------------------------------|-------|------|
| R1  | ID válido, único, coerente com pasta e nome do arquivo                                           | erro  | §5.2.8.2 |
| R2  | Toda referência existe e é de tipo permitido; sem auto-referência                                | erro  | §5.2.6 |
| R3  | Todo REQ tem ≥1 `origem`                                                                          | erro  | §5.2.6 |
| R4  | Todo REQ ativo é verificado por ≥1 AC ativo                                                       | erro  | §5.2.5 |
| R5  | RNF tem `categoria` válida e `metrica.alvo` não vazio                                             | erro  | §9.6.14 |
| R6  | RNF com `escopo: local` tem ≥1 `restringe`; RNF `global` não tem `restringe`                      | erro  | §5.2.8.3 nota 1 |
| R7  | US com status `aprovado`/`implementado`/`verificado` origina ≥1 REQ (direto ou via UC)            | erro  | §5.2.6 |
| R8  | Todo UC tem ≥1 `historias`                                                                        | erro  | §5.2.6 |
| R9  | Artefato ativo referenciando artefato inativo                                                     | aviso | §5.2.6 |
| R10 | `restringe` em RF; `categoria` preenchida em RF; campo desconhecido no front matter               | erro / aviso / aviso | — |
| R11 | Ciclo em `deriva_de` ou `depende_de`                                                              | erro  | §5.2.6 |
| R12 | Seções obrigatórias do corpo ausentes (§3.5); AC sem bloco gherkin com Dado/Quando/Então           | erro  | — |
| R13 | REQ com status `verificado` cujos AC não estão todos `verificado`                                 | aviso | — |
| R14 | Status de um artefato à frente do status de algo de que depende (ex.: REQ `implementado` com `origem` em `rascunho`) | aviso | — |

---

## 5. Requisitos da CLI `spec`

### 5.1 Gerais

- **T-01** Rust estável (MSRV declarado em `Cargo.toml`, `rust-version`), edition 2021, binário único chamado `spec`, sem dependências de runtime (nada de Python/Node para executar).
- **T-02** Instalável com `cargo install --path .`; releases com binários pré-compilados para Linux (x86_64, aarch64, musl), macOS (x86_64, aarch64) e Windows (x86_64) publicados por `release.yml`.
- **T-02a** Crates sugeridas (o agente PODE trocar, registrando o motivo em `docs/DECISOES.md`):

  | Necessidade | Sugestão |
  |---|---|
  | CLI | `clap` (derive) |
  | Serialização | `serde`, `serde_json` |
  | YAML | crate **mantida** com suporte a serde e, de preferência, posições (linha/coluna) dos nós — avaliar `saphyr`/`serde-saphyr`, `serde_norway`, `yaml-rust2`. **Não usar `serde_yaml`** (arquivado). Verificar o estado de manutenção na data da implementação. |
  | JSON Schema | `schemars` (gerar a partir dos tipos) + `jsonschema` (validar) |
  | Varredura | `walkdir` ou `ignore` |
  | Slug | `deunicode` (remoção de acentos) |
  | Regex | `regex` |
  | Erros | `thiserror` (biblioteca interna), `anyhow` só em `main.rs` |
  | Cores no terminal | `anstream`/`owo-colors`, desligáveis com `--sem-cor` e `NO_COLOR` |
  | Testes | `assert_cmd`, `predicates`, `tempfile`, `insta` (snapshots), `criterion` (bench) |

- **T-02b** Arquitetura: núcleo puro (`carregar` → `modelo` → `validar`/`rastrear` → `relatorio`) sem I/O além da leitura inicial; `cli.rs` é a única camada que escreve em stdout/disco. `Diagnostico { nivel, regra, arquivo, linha: Option<u32>, mensagem, dica }` é o tipo comum de saída.
- **T-02c** `cargo clippy -- -D warnings` e `cargo fmt --check` sem violações; nenhum `unwrap()`/`expect()` fora de testes, exceto em invariantes documentadas.
- **T-03** Opção global `--root <dir>` (padrão: procurar `docs/` subindo a partir do diretório atual).
- **T-04** Opção global `--formato texto|json` em `check`, `trace --stdout`, `impacto`, `mostrar`. A saída JSON DEVE ser estável e documentada no README.
- **T-05** Códigos de saída: `0` sucesso; `1` erros de validação; `2` uso incorreto; `3` erro de I/O ou YAML.
- **T-06** Mensagens no formato `NIVEL  caminho/arquivo.md[:linha]  Rx: mensagem`. A linha DEVERIA apontar para a chave YAML ofensora quando possível.
- **T-07** Nenhum comando, exceto `new`, `init`, `trace` e `fmt`, escreve em disco.

### 5.2 `spec init`

- **T-08** Cria a estrutura `docs/` (§2), os templates, `docs/README.md` (o padrão) e `docs/DECISOES.md`, sem sobrescrever arquivos existentes (`--forcar` para sobrescrever).
- **T-09** `--exemplo` também cria o exemplo de referência (§7).

### 5.3 `spec new <tipo> "<titulo>" [opções]`

- **T-10** `tipo` ∈ `us|uc|req|ac`. Calcula o próximo ID livre (maior número existente + 1, considerando também inativos), gera o slug a partir do título (minúsculo, sem acentos, `-`, máx. 50 chars) e cria o arquivo a partir do template.
- **T-11** Opções que preenchem relações: `--historias`, `--origem`, `--restringe`, `--deriva-de`, `--verifica`, `--contexto` (listas separadas por vírgula), e para REQ `--nf <categoria>` (define `tipo: nao_funcional` e `categoria`). Referências inválidas abortam com código 1, sem criar arquivo.
- **T-12** Imprime o caminho do arquivo criado.

### 5.4 `spec next <tipo>`

- **T-13** Imprime o próximo ID livre.

### 5.5 `spec check`

- **T-14** Executa R1–R14. `--estrito` trata avisos como erros.
- **T-15** Valida o front matter contra os JSON Schemas derivados dos tipos de `modelo.rs` (via `schemars`). O comando `spec schema --saida schemas/` grava os arquivos para uso em editores (ex.: extensão YAML do VS Code); o CI falha se os arquivos versionados divergirem do gerado.
- **T-16** Resumo final: `N artefatos, E erro(s), A aviso(s)`.

### 5.6 `spec trace`

- **T-17** Gera `docs/TRACE.md` com:
  1. tabela US → UC → REQ → AC (REQ incluindo os originados via UC);
  2. tabela de requisitos: ID+título, tipo, categoria, status, origem, restringe, restringido por, verificado por, método;
  3. RNF agrupados por categoria, mais a lista de categorias sem requisitos;
  4. indicadores de cobertura: % de REQ ativos com AC, % de AC automatizados, % de REQ por status;
  5. lista de órfãos (violações de R3, R4, R7, R8).
- **T-18** Links relativos a `docs/`. Saída determinística (ordenada por ID): rodar duas vezes sem mudanças não altera o arquivo.
- **T-19** `--stdout` imprime em vez de gravar; `--verificar` falha (código 1) se `TRACE.md` estiver desatualizado (para uso no CI).

### 5.7 `spec impacto <ID>`

- **T-20** Lista o fecho transitivo a jusante do artefato (o que pode ser afetado se ele mudar), agrupado por tipo. Ex.: `spec impacto US-0001` → UCs, REQs (incluindo derivados e RNF que restringem), ACs e `teste_ref`.
- **T-21** `--montante` lista o fecho a montante (de onde ele vem).

### 5.8 `spec grafo [ID]`

- **T-22** Emite um diagrama Mermaid `flowchart LR` de todo o conjunto ou do subgrafo de um ID (montante + jusante). Nós com rótulo `ID: titulo`, estilo por tipo e tracejado para inativos.

### 5.9 `spec lint`

- **T-23** Analisa a seção `## Enunciado` dos REQ (§5.2.7) e emite avisos para:
  - termos vagos (lista configurável): `adequado`, `adequadamente`, `rapido`, `rapidamente`, `amigavel`, `facil`, `eficiente`, `flexivel`, `robusto`, `etc`, `no minimo possivel`, `se possivel`, `quando apropriado`, `suportar`, `e/ou`, `aproximadamente`, `sempre`, `nunca`, `todos`, `qualquer` (comparação sem acento e sem diferenciar maiúsculas);
  - ausência de `deve`/`deveria`/`ira` (requisito sem verbo normativo);
  - mais de um `deve` no enunciado (provável violação de *singular*);
  - RNF sem número no enunciado ou em `metrica.alvo`.
- **T-24** Configuração opcional em `docs/.spec.yaml`: `categorias_extras`, `termos_vagos_extras`, `ignorar` (lista de `{id, regra}`).

### 5.10 `spec fmt`

- **T-25** Normaliza o front matter: ordem canônica das chaves (a dos templates), listas em formato flow (`[A, B]`), IDs ordenados nas listas, sem alterar o corpo. `--verificar` apenas reporta.

### 5.11 `spec mostrar <ID>`

- **T-26** Imprime atributos, relações diretas e inversas do artefato.

### 5.12 Integrações

- **T-27** `.pre-commit-hooks.yaml` com os hooks `spec-check` e `spec-fmt` (`language: rust`, para o pre-commit compilar o binário; documentar também a alternativa `language: system` com binário já instalado).
- **T-28** `.github/workflows/ci.yml`: `fmt`, `clippy`, `test`, verificação dos schemas e cobertura em matriz Linux/macOS/Windows. Incluir no README um exemplo de workflow para os **projetos usuários** que baixa o binário da release e roda `spec check --estrito` e `spec trace --verificar` em PRs que tocam `docs/`.
- **T-28a** `.github/workflows/release.yml`: ao criar tag `v*`, compila os alvos da T-02 e publica os binários com checksums SHA-256 (o agente PODE usar `cargo-dist`).

### 5.13 `spec scan <arquivo.json>... [--estrito]` — integração com o CoreSPT

- **T-36** Le um ou mais *scan documents* do CoreSPT (`docsdog-spec/scan.schema.json`/`relationship.schema.json`): relações `source -> predicate -> target` extraídas de código-fonte por uma ferramenta externa, por linguagem. `spec` não varre código-fonte — só consome o JSON já produzido (o CoreSPT, §14, delega essa extração a ferramentas externas).
- **T-37** Só quatro kinds do namespace `docsdog:` têm equivalente no padrão SDD e são cruzados contra `docs/`; os demais kinds válidos do CoreSPT e qualquer namespace externo (`jira:`, `github:`, etc.) são ignorados sem diagnóstico, por exigência da própria especificação (§8, §16: "implementations MUST ignore unknown namespaces"):

  | kind CoreSPT  | Tipo SDD |
  |---|---|
  | `usecase`     | `UC`  |
  | `requirement` | `REQ` |
  | `adr`         | `ADR` |
  | `userstory`   | `US`  |

  AC fica fora deste cruzamento — o vínculo código↔teste de aceite continua só por `AC.teste_ref`, sem duplicar mecanismo.
- **T-38** Regras de consistência (diagnósticos no mesmo formato de `check`, T-06):

  | #   | Regra | Nível |
  |-----|-------|-------|
  | RC1 | Relação malformada, ou `source`/`predicate`/`target` fora do formato do `relationship.schema.json` (o padrão de 3 partes de `target` só é cobrado do namespace `docsdog:`; outros namespaces só precisam da forma mínima `namespace:resto`, pois o próprio CoreSPT não interpreta namespaces externos) | erro |
  | RC2 | `target` em `docsdog:<kind>:<id>` com kind mapeado, mas `id` fora do formato `PREFIXO-NNNN` esperado, ou target incompleto | erro |
  | RC3 | `id` no formato certo, mas que não existe em `docs/` | erro |
  | RC4 | Artefato ativo de um dos quatro tipos mapeados sem nenhuma relação de código apontando pra ele **neste conjunto de scans** (premissa: a chamada recebeu todos os scan documents relevantes do projeto) | aviso |
- **T-39** Códigos de saída: os mesmos de `check` (T-05). `--estrito` trata avisos (RC4) como erros.

---

## 6. Requisitos não funcionais da ferramenta

| ID   | Categoria          | Requisito | Métrica |
|------|--------------------|-----------|---------|
| T-29 | desempenho         | `spec check` em 2.000 artefatos (build release) | ≤ 500 ms em notebook comum; medido por `criterion` |
| T-30 | portabilidade      | Funciona em Linux, macOS e Windows; caminhos impressos sempre com `/` | CI em matriz dos três SOs |
| T-31 | manutenibilidade   | Cobertura de testes de `validar.rs` e `rastrear.rs` | ≥ 90% de linhas (`cargo llvm-cov`) |
| T-32 | manutenibilidade   | Enums, categorias e tabela de relações em um único módulo (`modelo.rs`) | nenhuma duplicação; schemas derivados dele |
| T-33 | confiabilidade     | Um arquivo com YAML inválido não interrompe a validação dos demais | erro reportado, demais validados |
| T-34 | usabilidade        | Toda mensagem de erro indica o arquivo, a regra e como corrigir | revisão dos testes de mensagem |
| T-35 | restricao_projeto  | Encoding UTF-8; finais de linha preservados | teste com CRLF |

---

## 7. Exemplo de referência (`spec init --exemplo`)

Domínio: recuperação de senha. DEVE passar em `spec check --estrito` com 0 erros e 0 avisos.

| ID       | Tipo / categoria        | Relações |
|----------|-------------------------|----------|
| US-0001  | História: recuperar acesso após esquecer a senha | — |
| UC-0001  | Redefinir senha por e-mail | `historias: [US-0001]` |
| REQ-0001 | RF: enviar link de redefinição | `origem: [US-0001, UC-0001]` |
| REQ-0002 | RF: definir nova senha a partir do link (encerra sessões) | `origem: [UC-0001]`, `depende_de: [REQ-0001]` |
| REQ-0003 | RNF seguranca: link de uso único, expira em 30 min | `origem: [UC-0001]`, `restringe: [REQ-0001, REQ-0002]` |
| REQ-0004 | RNF desempenho: p95 ≤ 60 s até o provedor, 50 req/min | `origem: [US-0001]`, `restringe: [REQ-0001]`, `verificacao: analise` |
| REQ-0005 | RNF seguranca: não revelar se o e-mail está cadastrado | `origem: [UC-0001]`, `restringe: [UC-0001]` |
| AC-0001..0005 | Um AC por REQ, na mesma ordem | `verifica: [REQ-000n]`, `contexto: UC-0001` (AC-0004: `US-0001`) |

---

## 8. Templates (conteúdo exato a gerar em `docs/_templates/`)

Os templates DEVEM conter todas as chaves da §3.4–3.5 na ordem canônica, com comentários YAML explicando valores válidos, e as seções do corpo. O REQ DEVE incluir:

- a orientação de redação (§5.2.4): `[Condição] [Sujeito] deve [ação] [objeto] [restrição]`;
- o checklist das características (§5.2.5): necessário, apropriado, não ambíguo, completo, singular, factível, verificável, correto, conforme.

Use os templates entregues junto com esta spec (`US.md`, `UC.md`, `REQ.md`, `AC.md`) como ponto de partida exato.

---

## 9. `AGENTS.md` (para agentes que vão escrever specs)

Gerar um arquivo curto com:

1. Ordem de trabalho: US → (UC) → REQ → AC → `spec check` → `spec trace`.
2. Sempre criar artefatos com `spec new`, nunca numerar à mão.
3. Nunca editar `TRACE.md`; nunca reutilizar ou renumerar IDs.
4. Ao alterar o conteúdo de um artefato, incrementar `versao` e rodar `spec impacto <ID>` para revisar os afetados.
5. Ao implementar código: citar `REQ-xxxx`/`AC-xxxx` no commit e nomear testes `test_AC_xxxx_*`; preencher `teste_ref` no AC.
6. Um requisito por arquivo; RNF sempre com métrica e com `restringe` ou `escopo: global`.

---

## 10. Plano de entrega (marcos)

| Marco | Conteúdo | Pronto quando |
|-------|----------|---------------|
| M1 | `modelo.rs`, `carregar.rs`, `validar.rs` (R1–R8), `check`, `next` | testes dos critérios CA-01..CA-06 passam |
| M2 | `init`, `new`, `assets/` (templates, exemplo, `docs/README.md`) | CA-07..CA-09 |
| M3 | `trace`, `impacto`, `mostrar`, `grafo` | CA-10..CA-13 |
| M4 | R9–R14, `lint`, `fmt`, `schema`, `.spec.yaml` | CA-14..CA-17 |
| M5 | pre-commit, CI, release, bench, `AGENTS.md`, README da CLI, T-29..T-35 | CA-18..CA-21 |

Em todo marco: `cargo fmt --check`, `cargo clippy -- -D warnings` e `cargo test` verdes.

---

## 11. Critérios de aceite da entrega

Cada critério DEVE ter ao menos um teste automatizado com o ID no nome (`fn ca04_referencia_inexistente()`), em `tests/cli.rs` (ponta a ponta, via `assert_cmd` sobre fixtures copiadas para `tempfile::TempDir`) ou em testes unitários dos módulos. Saídas de texto/JSON/Mermaid/TRACE.md são verificadas por snapshot (`insta`).

| ID    | Critério |
|-------|----------|
| CA-01 | `spec check` no exemplo retorna código 0 e `12 artefatos, 0 erro(s), 0 aviso(s)`. |
| CA-02 | Arquivo `reqs/REQ-0007.md` com `id: REQ-0008` → erro R1, código 1. |
| CA-03 | Dois arquivos com o mesmo ID → erro R1 citando os dois caminhos. |
| CA-04 | AC com `verifica: [REQ-0099]` inexistente → erro R2; e o REQ que perdeu seu único AC → erro R4. |
| CA-05 | RNF sem `metrica.alvo` → R5; RNF `local` com `restringe: []` → R6; RF com `restringe` → R10. |
| CA-06 | US `aprovado` sem REQ originado (nem via UC) → R7; UC sem `historias` → R8. |
| CA-07 | `spec init --exemplo` em diretório vazio produz a árvore da §2 e o exemplo passa em `check --estrito`. |
| CA-08 | `spec new req "Tempo de login" --nf desempenho --origem US-0001 --restringe REQ-0001` cria `reqs/REQ-0006-tempo-de-login.md` com os campos preenchidos. |
| CA-09 | `spec new ac "x" --verifica REQ-0099` não cria arquivo e retorna 1. |
| CA-10 | `spec trace` duas vezes seguidas → arquivo idêntico; `--verificar` após editar um REQ sem regenerar → código 1. |
| CA-11 | `TRACE.md` do exemplo mostra REQ-0001 restringido por REQ-0003 e REQ-0004, e cobertura de AC de 100%. |
| CA-12 | `spec impacto US-0001` lista UC-0001, REQ-0001..0005 e AC-0001..0005. |
| CA-13 | `spec grafo REQ-0003` gera Mermaid contendo as arestas para REQ-0001, REQ-0002 e AC-0003 (snapshot); no CI Linux, a saída também é validada com `mmdc`. |
| CA-14 | Ciclo `REQ-A deriva_de REQ-B` e `REQ-B deriva_de REQ-A` → erro R11. |
| CA-15 | Enunciado "O sistema deve responder rapidamente e deve registrar log" → avisos de termo vago e de dois `deve`. |
| CA-16 | `spec fmt` reordena as chaves sem alterar o corpo; o segundo `fmt` não produz diferenças. |
| CA-17 | Categoria definida em `.spec.yaml` (`categorias_extras: [acessibilidade]`) é aceita por R5. |
| CA-18 | YAML malformado em um arquivo → erro de I/O daquele arquivo, os demais validados normalmente, código 3. |
| CA-19 | Bench `criterion` de `spec check` em fixture gerada com 2.000 artefatos: mediana ≤ 500 ms (build release). |
| CA-20 | CI verde em Linux, macOS e Windows, incluindo `clippy -D warnings` e cobertura ≥ 90% em `validar.rs`/`rastrear.rs`. |
| CA-21 | `spec schema --saida schemas/` reproduz byte a byte os schemas versionados; uma tag `v0.1.0` de teste gera os binários e checksums da T-02. |
| CA-22 | `spec scan` com um scan document cobrindo todos os artefatos ativos (US/UC/REQ/ADR) do exemplo de referência → código 0 com `--estrito`; um `target` `docsdog:requirement:REQ-0099` inexistente → erro RC3, código 1. |

---

## 12. Glossário

- **RF:** requisito funcional (`tipo: funcional`).
- **RNF:** requisito não funcional (`tipo: nao_funcional`), com categoria da §3.6.
- **A jusante / a montante:** mais concreto (AC) / mais abstrato (US) na cadeia US → UC → REQ → AC.
- **Ativo / inativo:** status fora de / dentro de `{rejeitado, obsoleto}`.
- **Fecho transitivo:** todos os artefatos alcançáveis seguindo as relações em uma direção.

---

## 13. Desvios registrados da implementação atual

Este documento é a especificação normativa que originou a implementação,
mas a implementação evoluiu depois e nem toda mudança foi retroalimentada
aqui. Esta seção registra as divergências conhecidas entre o texto acima e
o estado real do código, para que o documento continue útil sem fingir que
está 100% sincronizado. Os requisitos originais (T-xx, P-xx, §2, §3.4 etc.)
não foram reescritos — IDs de requisito e de teste continuam valendo como
estão.

| Item | Especificado | Realidade | Status |
|------|--------------|-----------|--------|
| T-01 — nome do binário | `spec` | `docsdog` | aceito — renomeação proposital, esta SPEC ficou desatualizada nesse ponto |
| T-01 — edition | 2021 | 2024 | aceito |
| T-01 — MSRV (`rust-version`) | obrigatório declarado em `Cargo.toml` | — | corrigido: `rust-version` foi adicionado aos dois `Cargo.toml` |
| §2 — layout do repositório | crate binário único, `Cargo.toml`/`src/` na raiz | workspace com dois crates: `docsdog-core` (biblioteca, núcleo puro) e `docsdog-cli` (binário `docsdog`) | aceito — permite reutilizar o núcleo em outros front-ends (ex.: uma futura GUI) |
| ADR, `--lang`, `.spec.yaml: idioma` | não existem nesta SPEC | implementados: tipo de artefato `ADR` (extensão DocsDog, campos `decisoes`/`substitui`), geração bilíngue pt-br/en-us (`docsdog init --lang`, `docsdog new --lang`) | aceito — extensão que nunca foi retroalimentada no texto normativo acima |
| §3.4 — `prioridade`/`risco`/`dificuldade`/`verificacao` | marcados `O` (obrigatório) | sempre implementados como campo opcional (`Option`, sem valor gerado por `new`), consistente nos templates dos dois idiomas e em todas as regras R1-R14 | **corrigido**: tabela §3.4 atualizada para `P` (opcional), para refletir o que templates, modelo e validação já faziam de forma consistente |
| Site de documentação publicado | — | o repositório chegou a ter um site mkdocs dedicado ao CoreSPT; foi removido por não ser prioridade no momento | descontinuado |
