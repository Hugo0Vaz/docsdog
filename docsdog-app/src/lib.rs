//! Camada de aplicacao para front-ends graficos. Diferente do
//! `docsdog-core` (puro), aqui ha I/O: abre projetos, grava arquivos
//! (atomicamente) e devolve DTOs serializaveis. Nao depende de nenhum
//! framework de UI, entao e testavel sem webview.

use std::fs;
use std::path::{Path, PathBuf};

use docsdog_core::carregar::{carregar_diretorio, diagnostico_de_erro};
use docsdog_core::config::{Config, Registro};
use docsdog_core::criar::{self, OpcoesNovo};
use docsdog_core::editar;
use docsdog_core::escanear::{self, VinculoCodigo};
use docsdog_core::i18n::Idioma;
use docsdog_core::lint::lint;
use docsdog_core::modelo::{Diagnostico, Documento, Nivel, TipoArtefato, schema_para};
use docsdog_core::rastrear::IndiceRelacoes;
use docsdog_core::validar::validar;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum ErroApp {
    #[error("pasta docs/ nao encontrada em '{0}'")]
    SemDocs(PathBuf),
    #[error("artefato '{0}' nao encontrado")]
    NaoEncontrado(String),
    #[error("idioma '{0}' invalido (use pt-br ou en-us)")]
    IdiomaInvalido(String),
    #[error("tipo '{0}' invalido (use us, uc, req, ac ou adr)")]
    TipoInvalido(String),
    #[error("referencias invalidas: {}", .0.join("; "))]
    Referencias(Vec<String>),
    #[error("{0}")]
    Edicao(#[from] editar::ErroEdicao),
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
    #[error("o arquivo mudou em disco desde que foi aberto; recarregue antes de salvar")]
    Conflito,
}

impl Serialize for ErroApp {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Resultado<T> = Result<T, ErroApp>;

#[derive(Debug, Clone)]
pub struct Projeto {
    pub raiz_docs: PathBuf,
}

/// Visao completa do projeto num instante: o que a UI precisa para renderizar.
#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub raiz_docs: PathBuf,
    pub idioma: &'static str,
    /// Pessoas, epicos e tags registrados em `.spec.yaml`.
    pub registro: Registro,
    pub documentos: Vec<Documento>,
    pub diagnosticos: Vec<Diagnostico>,
    pub lint: Vec<Diagnostico>,
    pub erros: usize,
    pub avisos: usize,
}

#[derive(Debug, Serialize)]
pub struct NovoCriado {
    pub id: String,
    pub caminho: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct No {
    pub id: String,
    pub tipo: TipoArtefato,
    pub titulo: String,
}

#[derive(Debug, Serialize)]
pub struct ArestaDto {
    pub de: String,
    pub para: String,
    pub campo: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Grafo {
    pub nos: Vec<No>,
    pub arestas: Vec<ArestaDto>,
}

/// Abre um projeto. Aceita a raiz do projeto (contendo `docs/`) ou a propria
/// pasta de documentos.
pub fn abrir(caminho: &Path) -> Resultado<Projeto> {
    let candidato = caminho.join("docs");
    if candidato.is_dir() {
        return Ok(Projeto {
            raiz_docs: candidato,
        });
    }
    if caminho.is_dir()
        && TipoArtefato::TODOS
            .iter()
            .any(|t| caminho.join(t.pasta()).is_dir())
    {
        return Ok(Projeto {
            raiz_docs: caminho.to_path_buf(),
        });
    }
    Err(ErroApp::SemDocs(caminho.to_path_buf()))
}

fn ordenar(d: &mut [Diagnostico]) {
    d.sort_by(|a, b| a.arquivo.cmp(&b.arquivo).then(a.linha.cmp(&b.linha)));
}

fn carregar_docs(p: &Projeto) -> (Vec<Documento>, Vec<Diagnostico>) {
    let mut docs = Vec::new();
    let mut diag = Vec::new();
    for r in carregar_diretorio(&p.raiz_docs) {
        match r {
            Ok(d) => docs.push(d),
            Err(e) => diag.push(diagnostico_de_erro(&e)),
        }
    }
    (docs, diag)
}

pub fn carregar(p: &Projeto) -> Snapshot {
    let config = Config::carregar(&p.raiz_docs);
    let (documentos, mut diagnosticos) = carregar_docs(p);
    diagnosticos.extend(validar(&documentos, &config.para_validacao()));
    ordenar(&mut diagnosticos);
    let mut lints = lint(&documentos, &config.para_lint());
    ordenar(&mut lints);
    let erros = diagnosticos
        .iter()
        .filter(|d| d.nivel == Nivel::Erro)
        .count();
    let avisos = diagnosticos
        .iter()
        .filter(|d| d.nivel == Nivel::Aviso)
        .count();
    Snapshot {
        raiz_docs: p.raiz_docs.clone(),
        idioma: config.idioma().token(),
        registro: config.registro.clone(),
        documentos,
        diagnosticos,
        lint: lints,
        erros,
        avisos,
    }
}

fn achar<'a>(docs: &'a [Documento], id: &str) -> Resultado<&'a Documento> {
    docs.iter()
        .find(|d| d.id() == id)
        .ok_or_else(|| ErroApp::NaoEncontrado(id.to_string()))
}

/// Grava via arquivo temporario + rename, para nunca deixar um arquivo pela metade.
fn gravar_atomico(destino: &Path, conteudo: &str) -> Resultado<()> {
    let tmp = destino.with_extension("md.tmp");
    fs::write(&tmp, conteudo).map_err(|e| ErroApp::Io(tmp.clone(), e))?;
    fs::rename(&tmp, destino).map_err(|e| ErroApp::Io(destino.to_path_buf(), e))
}

/// Salva um artefato editado. `conteudo_original` e o texto do arquivo como a
/// UI o abriu; se o disco divergir, aborta com `Conflito` (edicao externa).
pub fn salvar(
    p: &Projeto,
    id: &str,
    front_matter: serde_json::Value,
    corpo: &str,
    incrementar_versao: bool,
    conteudo_original: Option<&str>,
) -> Resultado<Snapshot> {
    let (docs, _) = carregar_docs(p);
    let doc = achar(&docs, id)?;
    if let Some(esperado) = conteudo_original {
        let atual =
            fs::read_to_string(&doc.caminho).map_err(|e| ErroApp::Io(doc.caminho.clone(), e))?;
        if atual != esperado {
            return Err(ErroApp::Conflito);
        }
    }
    let campos_json = front_matter.clone();
    let fm = editar::front_matter_de_json(doc.tipo(), front_matter)?;
    let novo = editar::aplicar_edicao(doc, fm, corpo, incrementar_versao)?;
    gravar_atomico(&doc.caminho, &novo)?;
    registrar_no_config(p, &campos_json);
    Ok(carregar(p))
}

/// Mantem `.spec.yaml` em dia com o que os documentos usam. Falha nao derruba a
/// gravacao do artefato (que ja ocorreu); o valor entra na proxima gravacao.
fn registrar_no_config(p: &Projeto, front_matter: &serde_json::Value) {
    if let Err(e) = Config::registrar(&p.raiz_docs, front_matter) {
        eprintln!("aviso: nao foi possivel atualizar .spec.yaml: {e}");
    }
}

/// Configuracao do projeto (`docs/.spec.yaml`) para o formulario de configuracao.
pub fn config_obter(p: &Projeto) -> Config {
    Config::carregar(&p.raiz_docs)
}

/// Grava a configuracao editada no formulario e devolve o snapshot revalidado
/// (categorias extras e regras ignoradas mudam os diagnosticos).
pub fn config_salvar(p: &Projeto, mut config: Config) -> Resultado<Snapshot> {
    if Idioma::de_token(&config.idioma).is_none() {
        return Err(ErroApp::Referencias(vec![format!(
            "idioma invalido: {}",
            config.idioma
        )]));
    }
    config.idioma = config.idioma().token().to_string();
    let caminho = p.raiz_docs.join(".spec.yaml");
    config
        .salvar(&p.raiz_docs)
        .map_err(|e| ErroApp::Io(caminho, e))?;
    Ok(carregar(p))
}

pub fn obsoletar(p: &Projeto, id: &str) -> Resultado<Snapshot> {
    let (docs, _) = carregar_docs(p);
    let doc = achar(&docs, id)?;
    gravar_atomico(&doc.caminho, &editar::obsoletar(doc))?;
    Ok(carregar(p))
}

/// Texto bruto do arquivo de um artefato (base para deteccao de conflito).
pub fn ler_bruto(p: &Projeto, id: &str) -> Resultado<String> {
    let (docs, _) = carregar_docs(p);
    let doc = achar(&docs, id)?;
    fs::read_to_string(&doc.caminho).map_err(|e| ErroApp::Io(doc.caminho.clone(), e))
}

pub fn criar(
    p: &Projeto,
    tipo_token: &str,
    titulo: &str,
    responsavel: &str,
    opcoes: &OpcoesNovo,
) -> Resultado<NovoCriado> {
    let tipo = TipoArtefato::de_token_cli(tipo_token)
        .ok_or_else(|| ErroApp::TipoInvalido(tipo_token.to_string()))?;
    let (docs, _) = carregar_docs(p);
    let problemas = criar::validar_referencias_novo(&docs, opcoes);
    if !problemas.is_empty() {
        return Err(ErroApp::Referencias(problemas));
    }
    let idioma = Config::carregar(&p.raiz_docs).idioma();
    let novo = criar::novo_artefato(&p.raiz_docs, idioma, tipo, titulo, responsavel, opcoes);
    let destino = p.raiz_docs.join(&novo.caminho_relativo);
    if let Some(pai) = destino.parent() {
        fs::create_dir_all(pai).map_err(|e| ErroApp::Io(pai.to_path_buf(), e))?;
    }
    gravar_atomico(&destino, &novo.conteudo)?;
    registrar_no_config(p, &serde_json::json!({ "responsavel": responsavel }));
    let id = id_do_arquivo(&destino);
    Ok(NovoCriado {
        id,
        caminho: destino,
    })
}

/// Front matter inicial de um formulario de criacao: todos os campos do tipo
/// (os opcionais como `null`), sem `id`/`versao` (definidos na criacao).
pub fn esqueleto(tipo_token: &str, responsavel: &str) -> Resultado<serde_json::Value> {
    use serde_json::json;
    let tipo = TipoArtefato::de_token_cli(tipo_token)
        .ok_or_else(|| ErroApp::TipoInvalido(tipo_token.to_string()))?;
    Ok(match tipo {
        TipoArtefato::Us => json!({
            "titulo": "", "status": "rascunho", "responsavel": responsavel, "prioridade": null,
            "tags": [], "stakeholders": [], "epico": null, "decisoes": []
        }),
        TipoArtefato::Uc => json!({
            "titulo": "", "status": "rascunho", "responsavel": responsavel, "prioridade": null,
            "tags": [], "atores": {"primario": "", "secundarios": []}, "historias": [], "decisoes": []
        }),
        TipoArtefato::Req => json!({
            "titulo": "", "status": "rascunho", "responsavel": responsavel, "prioridade": null,
            "risco": null, "dificuldade": null, "verificacao": null, "tags": [],
            "tipo": "funcional", "categoria": null, "subtipo": null, "escopo": null,
            "origem": [], "deriva_de": [], "restringe": [], "depende_de": [], "conflita_com": [],
            "decisoes": []
        }),
        TipoArtefato::Ac => json!({
            "titulo": "", "status": "rascunho", "responsavel": responsavel, "verificacao": null,
            "tags": [], "verifica": [], "contexto": null, "automatizado": false,
            "teste_ref": null, "decisoes": []
        }),
        TipoArtefato::Adr => json!({
            "titulo": "", "status": "rascunho", "responsavel": responsavel, "tags": [],
            "substitui": [], "data_decisao": null, "decisores": [], "consultados": [],
            "informados": []
        }),
    })
}

/// Remove do topo os campos vazios (`null` e `""`), que o formulario usa para
/// "nao preenchido".
fn sem_vazios(mut campos: serde_json::Value) -> serde_json::Value {
    if let Some(obj) = campos.as_object_mut() {
        obj.retain(|_, v| !(v.is_null() || v.as_str().is_some_and(str::is_empty)));
    }
    campos
}

/// Cria um artefato a partir do front matter completo preenchido na UI
/// ("modo avancado"). Valida as referencias como `criar`.
pub fn criar_avancado(
    p: &Projeto,
    tipo_token: &str,
    campos: serde_json::Value,
) -> Resultado<NovoCriado> {
    let tipo = TipoArtefato::de_token_cli(tipo_token)
        .ok_or_else(|| ErroApp::TipoInvalido(tipo_token.to_string()))?;
    let campos = sem_vazios(campos);
    let para_registro = campos.clone();
    if campos
        .get("titulo")
        .and_then(|t| t.as_str())
        .is_none_or(|t| t.trim().is_empty())
    {
        return Err(ErroApp::Referencias(vec!["o titulo e obrigatorio".into()]));
    }
    let opcoes: OpcoesNovo = serde_json::from_value(campos.clone()).unwrap_or_default();
    let (docs, _) = carregar_docs(p);
    let problemas = criar::validar_referencias_novo(&docs, &opcoes);
    if !problemas.is_empty() {
        return Err(ErroApp::Referencias(problemas));
    }
    let idioma = Config::carregar(&p.raiz_docs).idioma();
    let novo = criar::novo_artefato_de_front_matter(&p.raiz_docs, idioma, tipo, campos)?;
    let destino = p.raiz_docs.join(&novo.caminho_relativo);
    if let Some(pai) = destino.parent() {
        fs::create_dir_all(pai).map_err(|e| ErroApp::Io(pai.to_path_buf(), e))?;
    }
    gravar_atomico(&destino, &novo.conteudo)?;
    registrar_no_config(p, &para_registro);
    Ok(NovoCriado {
        id: id_do_arquivo(&destino),
        caminho: destino,
    })
}

fn id_do_arquivo(destino: &Path) -> String {
    let nome = destino
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    nome.split('-').take(2).collect::<Vec<_>>().join("-")
}

pub fn grafo(p: &Projeto, foco: Option<&str>) -> Grafo {
    let (docs, _) = carregar_docs(p);
    let indice = IndiceRelacoes::construir(&docs);
    let incluidos: Option<Vec<&str>> = foco.map(|f| {
        let mut v = indice.fecho_montante(f);
        v.extend(indice.fecho_jusante(f));
        v.push(f);
        v
    });
    let visivel = |id: &str| incluidos.as_ref().is_none_or(|v| v.contains(&id));
    let nos = docs
        .iter()
        .filter(|d| visivel(d.id()))
        .map(|d| No {
            id: d.id().to_string(),
            tipo: d.tipo(),
            titulo: d.front_matter.titulo().to_string(),
        })
        .collect();
    let mut arestas = Vec::new();
    for d in docs.iter().filter(|d| visivel(d.id())) {
        for (campo, ids) in d.front_matter.relacoes_saida() {
            for alvo in ids.into_iter().filter(|a| visivel(a)) {
                arestas.push(ArestaDto {
                    de: d.id().to_string(),
                    para: alvo.to_string(),
                    campo,
                });
            }
        }
    }
    Grafo { nos, arestas }
}

pub fn impacto(p: &Projeto, id: &str, montante: bool) -> Resultado<Vec<String>> {
    let (docs, _) = carregar_docs(p);
    achar(&docs, id)?;
    let indice = IndiceRelacoes::construir(&docs);
    let fecho = if montante {
        indice.fecho_montante(id)
    } else {
        indice.fecho_jusante(id)
    };
    let mut v: Vec<String> = fecho.into_iter().map(str::to_string).collect();
    v.sort();
    Ok(v)
}

/// Resultado de cruzar scans prontos (CoreSPT) com os artefatos.
#[derive(Debug, Serialize)]
pub struct ResultadoScan {
    pub vinculos: Vec<VinculoCodigo>,
    pub diagnosticos: Vec<Diagnostico>,
}

pub fn escanear_arquivos(p: &Projeto, arquivos: &[PathBuf]) -> ResultadoScan {
    let (docs, _) = carregar_docs(p);
    let mut diagnosticos = Vec::new();
    let mut scans = Vec::new();
    for a in arquivos {
        match escanear::carregar_arquivo(a) {
            Ok(s) => scans.push((a.clone(), s)),
            Err(e) => diagnosticos.push(escanear::diagnostico_de_erro(&e)),
        }
    }
    diagnosticos.extend(escanear::escanear(&docs, &scans));
    ordenar(&mut diagnosticos);
    ResultadoScan {
        vinculos: escanear::vinculos_de_codigo(&docs, &scans),
        diagnosticos,
    }
}

/// JSON Schema do front matter de um tipo (para gerar formularios).
pub fn schema(tipo_token: &str) -> Resultado<serde_json::Value> {
    let tipo = TipoArtefato::de_token_cli(tipo_token)
        .ok_or_else(|| ErroApp::TipoInvalido(tipo_token.to_string()))?;
    Ok(serde_json::to_value(schema_para(tipo)).unwrap_or_default())
}

// ── Projetos sem padronizacao ─────────────────────────────────────────

/// Em que pe esta uma pasta, do ponto de vista do padrao SDD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPasta {
    /// Ja tem `docs/` com ao menos uma pasta de tipo (us/, uc/, reqs/, ac/, adr/).
    Padronizado,
    /// Nao tem `docs/`.
    SemDocs,
    /// Tem `docs/`, mas sem a estrutura do padrao (pode ter docs de outro formato).
    DocsNaoPadronizado,
}

#[derive(Debug, Serialize)]
pub struct Inspecao {
    pub estado: EstadoPasta,
    pub raiz_docs: PathBuf,
    /// Arquivos `.md` ja presentes em `docs/` (ficam intocados por `inicializar`).
    pub markdown_existentes: Vec<PathBuf>,
}

fn tem_estrutura(raiz_docs: &Path) -> bool {
    TipoArtefato::TODOS
        .iter()
        .any(|t| raiz_docs.join(t.pasta()).is_dir())
}

fn markdown_em(raiz_docs: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let mut pilha = vec![raiz_docs.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        let Ok(entradas) = fs::read_dir(&dir) else {
            continue;
        };
        for e in entradas.flatten() {
            let c = e.path();
            if c.is_dir() {
                pilha.push(c);
            } else if c.extension().and_then(|x| x.to_str()) == Some("md") {
                v.push(c);
            }
        }
    }
    v.sort();
    v
}

/// Classifica `caminho` (raiz do projeto ou a propria pasta de docs) sem alterar nada.
pub fn inspecionar(caminho: &Path) -> Inspecao {
    let (raiz_docs, existe) = if tem_estrutura(caminho) {
        (caminho.to_path_buf(), true)
    } else {
        let d = caminho.join("docs");
        let existe = d.is_dir();
        (d, existe)
    };
    let estado = if !existe {
        EstadoPasta::SemDocs
    } else if tem_estrutura(&raiz_docs) {
        EstadoPasta::Padronizado
    } else {
        EstadoPasta::DocsNaoPadronizado
    };
    let markdown_existentes = if existe {
        markdown_em(&raiz_docs)
    } else {
        Vec::new()
    };
    Inspecao {
        estado,
        raiz_docs,
        markdown_existentes,
    }
}

#[derive(Debug, Serialize)]
pub struct ResultadoInit {
    pub criados: Vec<PathBuf>,
    /// Ja existiam e nao foram sobrescritos.
    pub ignorados: Vec<PathBuf>,
}

/// Cria a estrutura do padrao em `<caminho>/docs`. Nunca sobrescreve arquivo
/// existente; devolve o que criou e o que pulou.
pub fn inicializar(
    caminho: &Path,
    idioma_token: &str,
    com_exemplo: bool,
) -> Resultado<(Projeto, ResultadoInit)> {
    let idioma = Idioma::de_token(idioma_token)
        .ok_or_else(|| ErroApp::IdiomaInvalido(idioma_token.to_string()))?;
    if !caminho.is_dir() {
        return Err(ErroApp::SemDocs(caminho.to_path_buf()));
    }
    let raiz_docs = if tem_estrutura(caminho) {
        caminho.to_path_buf()
    } else {
        caminho.join("docs")
    };
    for t in TipoArtefato::TODOS {
        let pasta = raiz_docs.join(t.pasta());
        fs::create_dir_all(&pasta).map_err(|e| ErroApp::Io(pasta, e))?;
    }
    let mut arquivos = criar::arquivos_init(idioma, com_exemplo);
    arquivos.push(criar::ArquivoGerado {
        caminho_relativo: PathBuf::from(".spec.yaml"),
        conteudo: format!("idioma: {}\n", idioma.token()),
    });
    let mut res = ResultadoInit {
        criados: Vec::new(),
        ignorados: Vec::new(),
    };
    for a in arquivos {
        let destino = raiz_docs.join(&a.caminho_relativo);
        if destino.exists() {
            res.ignorados.push(destino);
            continue;
        }
        if let Some(pai) = destino.parent() {
            fs::create_dir_all(pai).map_err(|e| ErroApp::Io(pai.to_path_buf(), e))?;
        }
        gravar_atomico(&destino, &a.conteudo)?;
        res.criados.push(destino);
    }
    Ok((Projeto { raiz_docs }, res))
}

#[cfg(test)]
mod testes {
    use super::*;

    const US: &str = "---\nid: US-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\n---\n\n**Como** eu\n**Quero** X\n**Para** Y\n\n## Contexto\n\nX.\n";

    fn projeto() -> (tempfile::TempDir, Projeto) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("docs/us")).unwrap();
        fs::write(dir.path().join("docs/us/US-0001-x.md"), US).unwrap();
        let p = abrir(dir.path()).unwrap();
        (dir, p)
    }

    #[test]
    fn abre_pela_raiz_e_pela_pasta_docs() {
        let (d, _) = projeto();
        assert!(abrir(d.path().join("docs").as_path()).is_ok());
        assert!(matches!(
            abrir(Path::new("/nao/existe")),
            Err(ErroApp::SemDocs(_))
        ));
    }

    #[test]
    fn carrega_snapshot_serializavel() {
        let (_d, p) = projeto();
        let s = carregar(&p);
        assert_eq!(s.documentos.len(), 1);
        serde_json::to_string(&s).unwrap();
    }

    #[test]
    fn salva_com_conflito_e_sem() {
        let (_d, p) = projeto();
        let fm = serde_json::json!({"id":"US-0001","titulo":"Novo","status":"aprovado","versao":1,"responsavel":"F"});
        let original = ler_bruto(&p, "US-0001").unwrap();
        let s = salvar(&p, "US-0001", fm.clone(), "corpo\n", true, Some(&original)).unwrap();
        assert_eq!(s.documentos[0].front_matter.versao(), 2);
        // original ficou velho -> conflito
        let r = salvar(&p, "US-0001", fm, "corpo\n", false, Some(&original));
        assert!(matches!(r, Err(ErroApp::Conflito)));
    }

    #[test]
    fn cria_e_obsoleta() {
        let (_d, p) = projeto();
        let n = criar(
            &p,
            "uc",
            "Fluxo",
            "F",
            &OpcoesNovo {
                historias: vec!["US-0001".into()],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(n.id, "UC-0001");
        assert!(
            criar(
                &p,
                "uc",
                "Ruim",
                "F",
                &OpcoesNovo {
                    historias: vec!["US-9999".into()],
                    ..Default::default()
                }
            )
            .is_err()
        );
        let s = obsoletar(&p, "UC-0001").unwrap();
        assert_eq!(s.documentos.len(), 2);
    }

    #[test]
    fn grafo_e_impacto() {
        let (_d, p) = projeto();
        criar(
            &p,
            "uc",
            "Fluxo",
            "F",
            &OpcoesNovo {
                historias: vec!["US-0001".into()],
                ..Default::default()
            },
        )
        .unwrap();
        let g = grafo(&p, None);
        assert_eq!(g.nos.len(), 2);
        assert_eq!(g.arestas.len(), 1);
        assert_eq!(impacto(&p, "US-0001", false).unwrap(), vec!["UC-0001"]);
    }

    #[test]
    fn scan_devolve_vinculos_e_diagnosticos() {
        let (d, p) = projeto();
        let scan = d.path().join("scan.json");
        fs::write(&scan, r#"{"version":"0.1","relationships":[
            {"source":"rust://a.rs#L1","predicate":"implements","target":"docsdog:userstory:US-0001"},
            {"source":"rust://a.rs#L2","predicate":"requires","target":"docsdog:requirement:REQ-0009"}]}"#).unwrap();
        let r = escanear_arquivos(&p, &[scan, d.path().join("nao-existe.json")]);
        assert_eq!(r.vinculos.len(), 1);
        assert_eq!(r.vinculos[0].artefato, "US-0001");
        let regras: Vec<_> = r.diagnosticos.iter().map(|d| d.regra).collect();
        assert!(regras.contains(&"RC3"), "{regras:?}");
    }

    #[test]
    fn inspeciona_os_tres_estados() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(inspecionar(d.path()).estado, EstadoPasta::SemDocs);
        fs::create_dir_all(d.path().join("docs/legado")).unwrap();
        fs::write(d.path().join("docs/legado/notas.md"), "# x").unwrap();
        let i = inspecionar(d.path());
        assert_eq!(i.estado, EstadoPasta::DocsNaoPadronizado);
        assert_eq!(i.markdown_existentes.len(), 1);
        inicializar(d.path(), "pt-br", false).unwrap();
        assert_eq!(inspecionar(d.path()).estado, EstadoPasta::Padronizado);
    }

    #[test]
    fn inicializar_nao_sobrescreve_e_gera_projeto_valido() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("docs")).unwrap();
        fs::write(d.path().join("docs/README.md"), "meu readme").unwrap();
        let (p, r) = inicializar(d.path(), "en-us", true).unwrap();
        assert_eq!(
            fs::read_to_string(d.path().join("docs/README.md")).unwrap(),
            "meu readme"
        );
        assert!(r.ignorados.iter().any(|c| c.ends_with("README.md")));
        let s = carregar(&p);
        assert_eq!(s.idioma, "en-us");
        assert!(!s.documentos.is_empty());
        assert_eq!(s.erros, 0, "{:#?}", s.diagnosticos);
        // segunda chamada e idempotente
        let (_, r2) = inicializar(d.path(), "en-us", true).unwrap();
        assert!(r2.criados.is_empty());
        assert!(matches!(
            inicializar(d.path(), "xx", false),
            Err(ErroApp::IdiomaInvalido(_))
        ));
    }

    #[test]
    fn esqueleto_mais_campos_obrigatorios_vira_front_matter_valido() {
        for tipo in ["us", "uc", "req", "ac", "adr"] {
            let mut e = esqueleto(tipo, "F").unwrap();
            e["titulo"] = "T".into();
            let mut com_id = sem_vazios(e);
            com_id["id"] = "X-0001".into();
            com_id["versao"] = 1.into();
            let t = TipoArtefato::de_token_cli(tipo).unwrap();
            editar::front_matter_de_json(t, com_id).unwrap_or_else(|er| panic!("{tipo}: {er}"));
        }
    }

    #[test]
    fn criar_avancado_grava_todos_os_campos_e_valida_referencias() {
        let (_d, p) = projeto();
        let mut e = esqueleto("req", "Ana").unwrap();
        e["titulo"] = "Enviar link".into();
        e["origem"] = serde_json::json!(["US-0001"]);
        e["prioridade"] = "alta".into();
        e["tags"] = serde_json::json!(["auth"]);
        let n = criar_avancado(&p, "req", e.clone()).unwrap();
        assert_eq!(n.id, "REQ-0001");
        let s = carregar(&p);
        let doc = s.documentos.iter().find(|d| d.id() == "REQ-0001").unwrap();
        let v = serde_json::to_value(&doc.front_matter).unwrap();
        assert_eq!(v["prioridade"], "alta");
        assert_eq!(v["tags"][0], "auth");
        assert_eq!(v["versao"], 1);
        // referencia inexistente aborta sem gravar
        e["origem"] = serde_json::json!(["US-9999"]);
        assert!(matches!(
            criar_avancado(&p, "req", e.clone()),
            Err(ErroApp::Referencias(_))
        ));
        assert_eq!(carregar(&p).documentos.len(), 2);
        // titulo vazio
        e["titulo"] = "".into();
        assert!(criar_avancado(&p, "req", e).is_err());
    }
}
