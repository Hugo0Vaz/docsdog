//! Comandos Tauri: camada fina sobre `docsdog-app`. O projeto aberto fica no
//! estado da aplicacao; toda logica de negocio vive em `docsdog-app`/`core`.

use std::path::PathBuf;
use std::sync::Mutex;

use docsdog_app::{
    self as app, ErroApp, Grafo, Inspecao, NovoCriado, Projeto, ResultadoInit, ResultadoScan,
    Snapshot,
};
use docsdog_core::config::Config;
use docsdog_core::criar::OpcoesNovo;
use tauri::State;

#[derive(Default)]
struct Estado(Mutex<Option<Projeto>>);

fn projeto(e: &State<Estado>) -> Result<Projeto, ErroApp> {
    e.0.lock()
        .unwrap()
        .clone()
        .ok_or_else(|| ErroApp::SemDocs(PathBuf::new()))
}

#[tauri::command]
fn abrir_projeto(caminho: PathBuf, e: State<Estado>) -> Result<Snapshot, ErroApp> {
    let p = app::abrir(&caminho)?;
    let snap = app::carregar(&p);
    *e.0.lock().unwrap() = Some(p);
    Ok(snap)
}

#[tauri::command]
fn inspecionar_projeto(caminho: PathBuf) -> Inspecao {
    app::inspecionar(&caminho)
}

#[derive(serde::Serialize)]
struct RespostaInit {
    snapshot: Snapshot,
    resultado: ResultadoInit,
}

#[tauri::command]
fn inicializar_projeto(
    caminho: PathBuf,
    idioma: String,
    exemplo: bool,
    e: State<Estado>,
) -> Result<RespostaInit, ErroApp> {
    let (p, resultado) = app::inicializar(&caminho, &idioma, exemplo)?;
    let snapshot = app::carregar(&p);
    *e.0.lock().unwrap() = Some(p);
    Ok(RespostaInit {
        snapshot,
        resultado,
    })
}

#[tauri::command]
fn recarregar(e: State<Estado>) -> Result<Snapshot, ErroApp> {
    Ok(app::carregar(&projeto(&e)?))
}

#[tauri::command]
fn ler_bruto(id: String, e: State<Estado>) -> Result<String, ErroApp> {
    app::ler_bruto(&projeto(&e)?, &id)
}

#[tauri::command]
fn salvar(
    id: String,
    front_matter: serde_json::Value,
    corpo: String,
    incrementar_versao: bool,
    conteudo_original: Option<String>,
    e: State<Estado>,
) -> Result<Snapshot, ErroApp> {
    app::salvar(
        &projeto(&e)?,
        &id,
        front_matter,
        &corpo,
        incrementar_versao,
        conteudo_original.as_deref(),
    )
}

#[tauri::command]
fn obsoletar(id: String, e: State<Estado>) -> Result<Snapshot, ErroApp> {
    app::obsoletar(&projeto(&e)?, &id)
}

#[tauri::command]
fn criar(
    tipo: String,
    titulo: String,
    responsavel: String,
    opcoes: OpcoesNovo,
    e: State<Estado>,
) -> Result<NovoCriado, ErroApp> {
    app::criar(&projeto(&e)?, &tipo, &titulo, &responsavel, &opcoes)
}

#[tauri::command]
fn esqueleto(tipo: String, responsavel: String) -> Result<serde_json::Value, ErroApp> {
    app::esqueleto(&tipo, &responsavel)
}

#[tauri::command]
fn criar_avancado(
    tipo: String,
    campos: serde_json::Value,
    e: State<Estado>,
) -> Result<NovoCriado, ErroApp> {
    app::criar_avancado(&projeto(&e)?, &tipo, campos)
}

#[tauri::command]
fn grafo(foco: Option<String>, e: State<Estado>) -> Result<Grafo, ErroApp> {
    Ok(app::grafo(&projeto(&e)?, foco.as_deref()))
}

#[tauri::command]
fn impacto(id: String, montante: bool, e: State<Estado>) -> Result<Vec<String>, ErroApp> {
    app::impacto(&projeto(&e)?, &id, montante)
}

#[tauri::command]
fn escanear(arquivos: Vec<PathBuf>, e: State<Estado>) -> Result<ResultadoScan, ErroApp> {
    Ok(app::escanear_arquivos(&projeto(&e)?, &arquivos))
}

#[tauri::command]
fn config_obter(e: State<Estado>) -> Result<Config, ErroApp> {
    Ok(app::config_obter(&projeto(&e)?))
}

#[tauri::command]
fn config_salvar(config: Config, e: State<Estado>) -> Result<Snapshot, ErroApp> {
    app::config_salvar(&projeto(&e)?, config)
}

#[tauri::command]
fn schema(tipo: String) -> Result<serde_json::Value, ErroApp> {
    app::schema(&tipo)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Estado::default())
        .invoke_handler(tauri::generate_handler![
            abrir_projeto,
            inspecionar_projeto,
            inicializar_projeto,
            recarregar,
            ler_bruto,
            salvar,
            obsoletar,
            criar,
            criar_avancado,
            esqueleto,
            grafo,
            impacto,
            escanear,
            schema,
            config_obter,
            config_salvar
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar o DocsDog");
}
