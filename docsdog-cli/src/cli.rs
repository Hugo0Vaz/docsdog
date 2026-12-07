//! Definicao dos comandos (T-01-T-07). So esta camada escreve em
//! stdout/stderr/disco (T-02b) — `docsdog-core` e puro.

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use docsdog_core::carregar::{carregar_diretorio, diagnostico_de_erro};
use docsdog_core::criar::{self, OpcoesNovo};
use docsdog_core::escanear;
use docsdog_core::i18n::Idioma;
use docsdog_core::modelo::{Diagnostico, Nivel, TipoArtefato};
use docsdog_core::validar::validar;
use owo_colors::OwoColorize;

#[derive(Parser)]
#[command(
    name = "docsdog",
    version,
    about = "Cria, valida e rastreia documentacao SDD (US/UC/REQ/AC/ADR)."
)]
pub struct Cli {
    /// Diretorio raiz do projeto (contem `docs/`). Padrao: procura subindo a
    /// partir do diretorio atual.
    #[arg(long, global = true)]
    root: Option<PathBuf>,

    /// Formato de saida.
    #[arg(long, global = true, value_enum, default_value_t = Formato::Texto)]
    formato: Formato,

    /// Desliga cores na saida (tambem respeita a variavel NO_COLOR).
    #[arg(long = "sem-cor", global = true, default_value_t = false)]
    sem_cor: bool,

    #[command(subcommand)]
    comando: Comando,
}

#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
pub enum Formato {
    Texto,
    Json,
}

// A CLI e parseada uma unica vez por execucao; o custo de copiar o maior
// variant nao justifica indirecao via Box nos campos de `New`.
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
enum Comando {
    /// Cria a estrutura docs/ (padrao, templates e, opcionalmente, o exemplo de referencia).
    Init {
        /// Sobrescreve arquivos ja existentes.
        #[arg(long, default_value_t = false)]
        forcar: bool,
        /// Tambem cria o exemplo de referencia completo (§7).
        #[arg(long, default_value_t = false)]
        exemplo: bool,
        /// Idioma dos templates/README gerados (pt-br ou en-us; padrao: docs/.spec.yaml, senao pt-br).
        #[arg(long = "lang")]
        lang: Option<String>,
    },
    /// Gera um novo artefato a partir do template do tipo.
    New {
        /// Tipo do artefato: us, uc, req, ac ou adr.
        tipo: String,
        /// Titulo do artefato.
        titulo: String,
        /// IDs de US/UC, separados por virgula (REQ).
        #[arg(long)]
        origem: Option<String>,
        /// IDs de US, separados por virgula (UC).
        #[arg(long)]
        historias: Option<String>,
        /// IDs de REQ/UC, separados por virgula (REQ, RNF local).
        #[arg(long)]
        restringe: Option<String>,
        /// IDs de REQ, separados por virgula (REQ).
        #[arg(long = "deriva-de")]
        deriva_de: Option<String>,
        /// IDs de REQ, separados por virgula (REQ).
        #[arg(long = "depende-de")]
        depende_de: Option<String>,
        /// IDs de REQ, separados por virgula, relacao simetrica (REQ).
        #[arg(long = "conflita-com")]
        conflita_com: Option<String>,
        /// IDs de REQ, separados por virgula (AC).
        #[arg(long)]
        verifica: Option<String>,
        /// ID de US ou UC (AC).
        #[arg(long)]
        contexto: Option<String>,
        /// IDs de ADR, separados por virgula (US/UC/REQ/AC).
        #[arg(long)]
        decisoes: Option<String>,
        /// IDs de ADR, separados por virgula (ADR).
        #[arg(long)]
        substitui: Option<String>,
        /// Categoria RNF: marca o REQ como nao_funcional com esta categoria.
        #[arg(long)]
        nf: Option<String>,
        /// Responsavel pelo artefato (padrao: git config user.name).
        #[arg(long)]
        responsavel: Option<String>,
        /// Idioma do corpo gerado (pt-br ou en-us; padrao: pt-br).
        #[arg(long = "lang")]
        lang: Option<String>,
    },
    /// Valida os artefatos em docs/ contra as regras R1-R8.
    Check {
        /// Trata avisos como erros.
        #[arg(long, default_value_t = false)]
        estrito: bool,
    },
    /// Imprime o proximo ID livre para um tipo (us|uc|req|ac|adr).
    Next { tipo: String },
    /// Gera docs/TRACE.md com a matriz de rastreabilidade e indicadores de cobertura.
    Trace {
        /// Imprime no stdout em vez de gravar docs/TRACE.md.
        #[arg(long, default_value_t = false)]
        stdout: bool,
        /// Falha (codigo 1) se docs/TRACE.md estiver desatualizado, sem gravar.
        #[arg(long, default_value_t = false)]
        verificar: bool,
    },
    /// Lista o fecho transitivo de um artefato (a jusante por padrao).
    Impacto {
        id: String,
        /// Lista o fecho a montante em vez de a jusante.
        #[arg(long, default_value_t = false)]
        montante: bool,
    },
    /// Emite um diagrama Mermaid `flowchart LR` de todo o conjunto, ou do subgrafo de um ID.
    Grafo { id: Option<String> },
    /// Imprime atributos, relacoes diretas e inversas de um artefato.
    Mostrar { id: String },
    /// Analisa a redacao dos requisitos (termos vagos, verbo normativo, singularidade).
    Lint,
    /// Normaliza o front matter de todos os artefatos (ordem de chaves, listas em flow).
    Fmt {
        /// So reporta o que seria alterado, sem gravar.
        #[arg(long, default_value_t = false)]
        verificar: bool,
    },
    /// Gera os JSON Schemas de cada tipo de artefato.
    Schema {
        /// Diretorio onde gravar os arquivos `<PREFIXO>.schema.json`.
        #[arg(long = "saida")]
        saida: PathBuf,
    },
    /// Cruza scan documents do CoreSPT (docsdog-spec) com os artefatos de docs/.
    Scan {
        /// Um ou mais arquivos de scan document (JSON).
        #[arg(required = true)]
        arquivos: Vec<PathBuf>,
        /// Trata avisos como erros.
        #[arg(long, default_value_t = false)]
        estrito: bool,
    },
}

/// Codigos de saida (T-05): 0 sucesso, 1 erro de validacao, 2 uso incorreto,
/// 3 erro de I/O ou YAML.
pub fn executar() -> i32 {
    let cli = Cli::parse();
    let cor = !cli.sem_cor && std::env::var_os("NO_COLOR").is_none();

    // `init` e o unico comando que roda sem que `docs/` ja exista: a raiz e
    // computada (nao procurada) a partir de `--root` (ou do diretorio atual).
    if let Comando::Init {
        forcar,
        exemplo,
        lang,
    } = &cli.comando
    {
        let raiz_docs = raiz_docs_alvo(cli.root.as_deref());
        return cmd_init(&raiz_docs, *forcar, *exemplo, lang.as_deref());
    }

    // `schema` nao depende de nenhum artefato existente — so dos tipos do
    // nucleo — entao tambem roda sem exigir `docs/`.
    if let Comando::Schema { saida } = &cli.comando {
        return cmd_schema(saida);
    }

    let raiz_docs = match resolver_raiz_docs(cli.root.as_deref()) {
        Ok(p) => p,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            return 2;
        }
    };

    match cli.comando {
        Comando::Init { .. } => unreachable!("tratado acima"),
        Comando::Schema { .. } => unreachable!("tratado acima"),
        Comando::Check { estrito } => cmd_check(&raiz_docs, estrito, cli.formato, cor),
        Comando::Next { tipo } => cmd_next(&raiz_docs, &tipo),
        Comando::Trace { stdout, verificar } => {
            cmd_trace(&raiz_docs, stdout, verificar, cli.formato)
        }
        Comando::Impacto { id, montante } => cmd_impacto(&raiz_docs, &id, montante, cli.formato),
        Comando::Grafo { id } => cmd_grafo(&raiz_docs, id.as_deref()),
        Comando::Mostrar { id } => cmd_mostrar(&raiz_docs, &id),
        Comando::Lint => cmd_lint(&raiz_docs, cor),
        Comando::Fmt { verificar } => cmd_fmt(&raiz_docs, verificar),
        Comando::Scan { arquivos, estrito } => {
            cmd_scan(&raiz_docs, &arquivos, estrito, cli.formato, cor)
        }
        Comando::New {
            tipo,
            titulo,
            origem,
            historias,
            restringe,
            deriva_de,
            depende_de,
            conflita_com,
            verifica,
            contexto,
            decisoes,
            substitui,
            nf,
            responsavel,
            lang,
        } => cmd_new(
            &raiz_docs,
            &tipo,
            &titulo,
            OpcoesNovo {
                origem: lista(&origem),
                historias: lista(&historias),
                restringe: lista(&restringe),
                deriva_de: lista(&deriva_de),
                depende_de: lista(&depende_de),
                conflita_com: lista(&conflita_com),
                verifica: lista(&verifica),
                contexto,
                decisoes: lista(&decisoes),
                substitui: lista(&substitui),
                nf_categoria: nf,
            },
            responsavel,
            lang,
        ),
    }
}

/// Divide uma lista separada por virgulas em IDs aparados, descartando
/// entradas vazias.
fn lista(opcao: &Option<String>) -> Vec<String> {
    opcao
        .as_deref()
        .map(|texto| {
            texto
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Caminho de `docs/` que `init` deve (criar e) usar: `--root`/docs, ou
/// `./docs` a partir do diretorio atual. Ao contrario de
/// `resolver_raiz_docs`, nao exige que a pasta ja exista.
fn raiz_docs_alvo(root: Option<&Path>) -> PathBuf {
    match root {
        Some(root) => root.join("docs"),
        None => std::env::current_dir().unwrap_or_default().join("docs"),
    }
}

/// Resolve `docs/` a partir de `--root` (quando dado) ou subindo a partir do
/// diretorio atual ate achar uma pasta `docs/` (T-03).
fn resolver_raiz_docs(root: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(root) = root {
        let candidato = root.join("docs");
        return if candidato.is_dir() {
            Ok(candidato)
        } else {
            Err(format!(
                "'{}' nao existe (--root aponta para o diretorio que contem docs/)",
                candidato.display()
            ))
        };
    }

    let cwd = std::env::current_dir()
        .map_err(|e| format!("nao foi possivel ler o diretorio atual: {e}"))?;
    let mut atual = cwd.as_path();
    loop {
        let candidato = atual.join("docs");
        if candidato.is_dir() {
            return Ok(candidato);
        }
        match atual.parent() {
            Some(pai) => atual = pai,
            None => {
                return Err(
                    "nao foi possivel encontrar 'docs/' subindo a partir do diretorio atual (use --root ou rode 'docsdog init')".into(),
                );
            }
        }
    }
}

fn cmd_init(raiz_docs: &Path, forcar: bool, exemplo: bool, lang: Option<&str>) -> i32 {
    let idioma = match lang {
        Some(token) => match Idioma::de_token(token) {
            Some(idioma) => idioma,
            None => {
                eprintln!("erro: idioma '{token}' invalido (use pt-br ou en-us)");
                return 2;
            }
        },
        None => Idioma::PADRAO,
    };

    for tipo in TipoArtefato::TODOS {
        let pasta = raiz_docs.join(tipo.pasta());
        if let Err(e) = std::fs::create_dir_all(&pasta) {
            eprintln!("erro: nao foi possivel criar {}: {e}", pasta.display());
            return 3;
        }
    }

    for arquivo in criar::arquivos_init(idioma, exemplo) {
        let destino = raiz_docs.join(&arquivo.caminho_relativo);
        if destino.exists() && !forcar {
            println!(
                "ignorado (ja existe): {}",
                docsdog_core::modelo::caminho_exibivel(&destino)
            );
            continue;
        }
        if let Some(pai) = destino.parent()
            && let Err(e) = std::fs::create_dir_all(pai)
        {
            eprintln!("erro: nao foi possivel criar {}: {e}", pai.display());
            return 3;
        }
        if let Err(e) = std::fs::write(&destino, &arquivo.conteudo) {
            eprintln!("erro: nao foi possivel gravar {}: {e}", destino.display());
            return 3;
        }
        println!(
            "Criado: {}",
            docsdog_core::modelo::caminho_exibivel(&destino)
        );
    }

    0
}

fn cmd_new(
    raiz_docs: &Path,
    tipo_token: &str,
    titulo: &str,
    opcoes: OpcoesNovo,
    responsavel: Option<String>,
    lang: Option<String>,
) -> i32 {
    let Some(tipo) = TipoArtefato::de_token_cli(tipo_token) else {
        eprintln!("erro: tipo '{tipo_token}' invalido (use us, uc, req, ac ou adr)");
        return 2;
    };

    let config = docsdog_core::config::Config::carregar(raiz_docs);
    let idioma = match lang.as_deref() {
        Some(token) => match Idioma::de_token(token) {
            Some(idioma) => idioma,
            None => {
                eprintln!("erro: idioma '{token}' invalido (use pt-br ou en-us)");
                return 2;
            }
        },
        None => config.idioma(),
    };

    let documentos: Vec<_> = carregar_diretorio(raiz_docs)
        .into_iter()
        .filter_map(Result::ok)
        .collect();

    let problemas = criar::validar_referencias_novo(&documentos, &opcoes);
    if !problemas.is_empty() {
        for problema in &problemas {
            eprintln!("erro: {problema}");
        }
        return 1;
    }

    let responsavel = responsavel.unwrap_or_else(responsavel_padrao);
    let novo = criar::novo_artefato(raiz_docs, idioma, tipo, titulo, &responsavel, &opcoes);
    let destino = raiz_docs.join(&novo.caminho_relativo);

    if let Some(pai) = destino.parent()
        && let Err(e) = std::fs::create_dir_all(pai)
    {
        eprintln!("erro: nao foi possivel criar {}: {e}", pai.display());
        return 3;
    }
    if let Err(e) = std::fs::write(&destino, &novo.conteudo) {
        eprintln!("erro: nao foi possivel gravar {}: {e}", destino.display());
        return 3;
    }
    if let Err(e) = docsdog_core::config::Config::registrar(
        raiz_docs,
        &serde_json::json!({ "responsavel": responsavel }),
    ) {
        eprintln!("aviso: nao foi possivel atualizar .spec.yaml: {e}");
    }

    println!("{}", docsdog_core::modelo::caminho_exibivel(&destino));
    0
}

/// `--responsavel` nao informado: tenta `git config user.name`, senao usa um
/// placeholder que o autor deve preencher.
fn responsavel_padrao() -> String {
    std::process::Command::new("git")
        .args(["config", "user.name"])
        .output()
        .ok()
        .filter(|saida| saida.status.success())
        .and_then(|saida| String::from_utf8(saida.stdout).ok())
        .map(|nome| nome.trim().to_string())
        .filter(|nome| !nome.is_empty())
        .unwrap_or_else(|| "PREENCHER".to_string())
}

fn cmd_check(raiz_docs: &Path, estrito: bool, formato: Formato, cor: bool) -> i32 {
    let resultados = carregar_diretorio(raiz_docs);

    let mut documentos = Vec::new();
    let mut diagnosticos = Vec::new();
    let mut houve_erro_io = false;

    for resultado in resultados {
        match resultado {
            Ok(doc) => documentos.push(doc),
            Err(erro) => {
                houve_erro_io |= erro.e_erro_de_io();
                diagnosticos.push(diagnostico_de_erro(&erro));
            }
        }
    }

    let total_artefatos = documentos.len();
    let config = docsdog_core::config::Config::carregar(raiz_docs);
    diagnosticos.extend(validar(&documentos, &config.para_validacao()));
    diagnosticos.sort_by(|a, b| a.arquivo.cmp(&b.arquivo).then(a.linha.cmp(&b.linha)));

    match formato {
        Formato::Texto => imprimir_texto(&diagnosticos, cor),
        Formato::Json => imprimir_json(&diagnosticos, total_artefatos),
    }

    let erros = diagnosticos
        .iter()
        .filter(|d| d.nivel == Nivel::Erro)
        .count();
    let avisos = diagnosticos
        .iter()
        .filter(|d| d.nivel == Nivel::Aviso)
        .count();

    if formato == Formato::Texto {
        println!("{total_artefatos} artefatos, {erros} erro(s), {avisos} aviso(s)");
    }

    if houve_erro_io {
        3
    } else if erros > 0 || (estrito && avisos > 0) {
        1
    } else {
        0
    }
}

fn cmd_scan(
    raiz_docs: &Path,
    arquivos: &[PathBuf],
    estrito: bool,
    formato: Formato,
    cor: bool,
) -> i32 {
    let resultados = carregar_diretorio(raiz_docs);

    let mut documentos = Vec::new();
    let mut diagnosticos = Vec::new();
    let mut houve_erro_io = false;

    for resultado in resultados {
        match resultado {
            Ok(doc) => documentos.push(doc),
            Err(erro) => {
                houve_erro_io |= erro.e_erro_de_io();
                diagnosticos.push(diagnostico_de_erro(&erro));
            }
        }
    }

    let mut scans_carregados = Vec::new();
    for arquivo in arquivos {
        match escanear::carregar_arquivo(arquivo) {
            Ok(scan) => scans_carregados.push((arquivo.clone(), scan)),
            Err(erro) => {
                houve_erro_io |= erro.e_erro_de_io();
                diagnosticos.push(escanear::diagnostico_de_erro(&erro));
            }
        }
    }

    let total_relacionamentos: usize = scans_carregados
        .iter()
        .map(|(_, scan)| scan.relationships.len())
        .sum();
    diagnosticos.extend(escanear::escanear(&documentos, &scans_carregados));
    diagnosticos.sort_by(|a, b| a.arquivo.cmp(&b.arquivo).then(a.linha.cmp(&b.linha)));

    match formato {
        Formato::Texto => imprimir_texto(&diagnosticos, cor),
        Formato::Json => imprimir_json_scan(&diagnosticos, total_relacionamentos),
    }

    let erros = diagnosticos
        .iter()
        .filter(|d| d.nivel == Nivel::Erro)
        .count();
    let avisos = diagnosticos
        .iter()
        .filter(|d| d.nivel == Nivel::Aviso)
        .count();

    if formato == Formato::Texto {
        println!("{total_relacionamentos} relacoes, {erros} erro(s), {avisos} aviso(s)");
    }

    if houve_erro_io {
        3
    } else if erros > 0 || (estrito && avisos > 0) {
        1
    } else {
        0
    }
}

fn imprimir_texto(diagnosticos: &[Diagnostico], cor: bool) {
    for d in diagnosticos {
        let caminho = docsdog_core::modelo::caminho_exibivel(&d.arquivo);
        let local = match d.linha {
            Some(l) => format!("{caminho}:{l}"),
            None => caminho,
        };
        let nivel = d.nivel.como_str().to_uppercase();
        let linha = format!("{nivel:<5}  {local}  {}: {}", d.regra, d.mensagem);
        if cor && d.nivel == Nivel::Erro {
            println!("{}", linha.red());
        } else if cor {
            println!("{}", linha.yellow());
        } else {
            println!("{linha}");
        }
        if let Some(dica) = &d.dica {
            println!("       dica: {dica}");
        }
    }
}

fn imprimir_json(diagnosticos: &[Diagnostico], total_artefatos: usize) {
    #[derive(serde::Serialize)]
    struct Saida<'a> {
        artefatos: usize,
        diagnosticos: &'a [Diagnostico],
    }
    let saida = Saida {
        artefatos: total_artefatos,
        diagnosticos,
    };
    match serde_json::to_string_pretty(&saida) {
        Ok(json) => println!("{json}"),
        Err(e) => eprintln!("erro ao serializar JSON: {e}"),
    }
}

fn imprimir_json_scan(diagnosticos: &[Diagnostico], total_relacionamentos: usize) {
    #[derive(serde::Serialize)]
    struct Saida<'a> {
        relacionamentos: usize,
        diagnosticos: &'a [Diagnostico],
    }
    let saida = Saida {
        relacionamentos: total_relacionamentos,
        diagnosticos,
    };
    match serde_json::to_string_pretty(&saida) {
        Ok(json) => println!("{json}"),
        Err(e) => eprintln!("erro ao serializar JSON: {e}"),
    }
}

fn cmd_next(raiz_docs: &Path, tipo_token: &str) -> i32 {
    match TipoArtefato::de_token_cli(tipo_token) {
        Some(tipo) => {
            println!("{}", docsdog_core::criar::proximo_id(raiz_docs, tipo));
            0
        }
        None => {
            eprintln!("erro: tipo '{tipo_token}' invalido (use us, uc, req, ac ou adr)");
            2
        }
    }
}

/// Carrega os documentos validos de `raiz_docs` para os comandos de
/// relatorio (trace/impacto/grafo/mostrar); falhas de carregamento sao
/// reportadas mas nao impedem o relatorio com o que pode ser lido (T-33).
fn carregar_documentos(raiz_docs: &Path) -> Vec<docsdog_core::modelo::Documento> {
    carregar_diretorio(raiz_docs)
        .into_iter()
        .filter_map(|r| match r {
            Ok(doc) => Some(doc),
            Err(e) => {
                eprintln!("aviso: {e}");
                None
            }
        })
        .collect()
}

fn cmd_trace(raiz_docs: &Path, stdout: bool, verificar: bool, formato: Formato) -> i32 {
    let documentos = carregar_documentos(raiz_docs);
    let config = docsdog_core::config::Config::carregar(raiz_docs);
    let conteudo =
        docsdog_core::relatorio::trace_markdown(&documentos, raiz_docs, &config.para_validacao());
    let destino = raiz_docs.join("TRACE.md");

    if stdout {
        match formato {
            Formato::Texto => print!("{conteudo}"),
            Formato::Json => match serde_json::to_string_pretty(&conteudo) {
                Ok(json) => println!("{json}"),
                Err(e) => {
                    eprintln!("erro ao serializar JSON: {e}");
                    return 3;
                }
            },
        }
        return 0;
    }

    if verificar {
        let atual = std::fs::read_to_string(&destino).unwrap_or_default();
        return if atual == conteudo {
            0
        } else {
            eprintln!(
                "erro: {} esta desatualizado (rode 'docsdog trace' para regenerar)",
                destino.display()
            );
            1
        };
    }

    if let Err(e) = std::fs::write(&destino, &conteudo) {
        eprintln!("erro: nao foi possivel gravar {}: {e}", destino.display());
        return 3;
    }
    println!(
        "Gerado: {}",
        docsdog_core::modelo::caminho_exibivel(&destino)
    );
    0
}

fn cmd_impacto(raiz_docs: &Path, id: &str, montante: bool, formato: Formato) -> i32 {
    let documentos = carregar_documentos(raiz_docs);
    if !documentos.iter().any(|d| d.id() == id) {
        eprintln!("erro: artefato '{id}' nao encontrado");
        return 2;
    }

    match formato {
        Formato::Texto => {
            println!(
                "{}",
                docsdog_core::relatorio::impacto_texto(id, &documentos, montante)
            );
        }
        Formato::Json => {
            let indice = docsdog_core::rastrear::IndiceRelacoes::construir(&documentos);
            let fecho = if montante {
                indice.fecho_montante(id)
            } else {
                indice.fecho_jusante(id)
            };
            let mut por_tipo: std::collections::BTreeMap<&str, Vec<&str>> =
                std::collections::BTreeMap::new();
            for id_alcancado in fecho {
                if let Some(doc) = documentos.iter().find(|d| d.id() == id_alcancado) {
                    por_tipo
                        .entry(doc.tipo().prefixo())
                        .or_default()
                        .push(id_alcancado);
                }
            }
            for ids in por_tipo.values_mut() {
                ids.sort_unstable();
            }
            let direcao = if montante { "montante" } else { "jusante" };
            let saida = serde_json::json!({ "id": id, "direcao": direcao, "artefatos": por_tipo });
            match serde_json::to_string_pretty(&saida) {
                Ok(json) => println!("{json}"),
                Err(e) => {
                    eprintln!("erro ao serializar JSON: {e}");
                    return 3;
                }
            }
        }
    }
    0
}

fn cmd_grafo(raiz_docs: &Path, id: Option<&str>) -> i32 {
    let documentos = carregar_documentos(raiz_docs);
    if let Some(id) = id
        && !documentos.iter().any(|d| d.id() == id)
    {
        eprintln!("erro: artefato '{id}' nao encontrado");
        return 2;
    }
    print!(
        "{}",
        docsdog_core::relatorio::grafo_mermaid(&documentos, id)
    );
    0
}

fn cmd_mostrar(raiz_docs: &Path, id: &str) -> i32 {
    let documentos = carregar_documentos(raiz_docs);
    match docsdog_core::relatorio::mostrar_texto(id, &documentos) {
        Some(texto) => {
            println!("{texto}");
            0
        }
        None => {
            eprintln!("erro: artefato '{id}' nao encontrado");
            2
        }
    }
}

fn cmd_lint(raiz_docs: &Path, cor: bool) -> i32 {
    let documentos = carregar_documentos(raiz_docs);
    let config = docsdog_core::config::Config::carregar(raiz_docs);
    let diagnosticos = docsdog_core::lint::lint(&documentos, &config.para_lint());
    imprimir_texto(&diagnosticos, cor);
    let avisos = diagnosticos.len();
    println!("{avisos} aviso(s)");
    0
}

fn cmd_fmt(raiz_docs: &Path, verificar: bool) -> i32 {
    let documentos = carregar_documentos(raiz_docs);
    let mut desatualizados = 0;

    for doc in &documentos {
        let normalizado = docsdog_core::fmt::normalizar(doc);
        let original = std::fs::read_to_string(&doc.caminho).unwrap_or_default();
        if normalizado == original {
            continue;
        }
        desatualizados += 1;
        if verificar {
            println!(
                "desatualizado: {}",
                docsdog_core::modelo::caminho_exibivel(&doc.caminho)
            );
        } else if let Err(e) = std::fs::write(&doc.caminho, &normalizado) {
            eprintln!(
                "erro: nao foi possivel gravar {}: {e}",
                doc.caminho.display()
            );
            return 3;
        } else {
            println!(
                "Normalizado: {}",
                docsdog_core::modelo::caminho_exibivel(&doc.caminho)
            );
        }
    }

    if verificar && desatualizados > 0 {
        1
    } else {
        0
    }
}

fn cmd_schema(saida: &Path) -> i32 {
    if let Err(e) = std::fs::create_dir_all(saida) {
        eprintln!("erro: nao foi possivel criar {}: {e}", saida.display());
        return 3;
    }
    for tipo in TipoArtefato::TODOS {
        let schema = docsdog_core::modelo::schema_para(tipo);
        let conteudo = match serde_json::to_string_pretty(&schema) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("erro ao serializar schema de {}: {e}", tipo.prefixo());
                return 3;
            }
        };
        let destino = saida.join(format!("{}.schema.json", tipo.prefixo()));
        if let Err(e) = std::fs::write(&destino, conteudo + "\n") {
            eprintln!("erro: nao foi possivel gravar {}: {e}", destino.display());
            return 3;
        }
        println!(
            "Gerado: {}",
            docsdog_core::modelo::caminho_exibivel(&destino)
        );
    }
    0
}
