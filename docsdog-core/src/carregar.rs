//! Varredura de `docs/`, split do front matter e parse YAML com posicao.
//!
//! Estrategia de parse (duas passagens, para isolar a biblioteca YAML do
//! resto do codigo): primeiro o front matter e lido de forma solta, em
//! `BTreeMap<String, Spanned<serde_json::Value>>`, o que da a linha de cada
//! chave de topo (`serde_saphyr::Spanned`) sem exigir que cada struct
//! tipado saiba de posicao. Esse mapa solto e entao convertido para um
//! `serde_json::Value` comum e deserializado no struct tipado do tipo
//! (`UsFrontMatter`, etc.) via `serde_json`. Chaves de topo que nao batem
//! com `modelo::campos_conhecidos` viram aviso R10, com a linha calculada
//! pela primeira passagem.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde_saphyr::Spanned;
use walkdir::WalkDir;

use crate::modelo::{
    AcFrontMatter, AdrFrontMatter, Diagnostico, Documento, FrontMatter, Nivel, ReqFrontMatter,
    TipoArtefato, UcFrontMatter, UsFrontMatter, campos_conhecidos,
};

/// Converte uma falha de carregamento em diagnostico, para ser exibida junto
/// com os diagnosticos de `validar` (T-33: um arquivo ruim nao impede o
/// relatorio dos demais).
pub fn diagnostico_de_erro(erro: &ErroCarregamento) -> Diagnostico {
    let regra = match erro {
        ErroCarregamento::Io(_, _) => "IO",
        ErroCarregamento::SemFrontMatter(_) => "FRONTMATTER",
        ErroCarregamento::YamlInvalido(_, _) => "YAML",
        ErroCarregamento::EsquemaInvalido(_, _, _) => "ESQUEMA",
    };
    Diagnostico {
        nivel: Nivel::Erro,
        regra,
        arquivo: erro.caminho().to_path_buf(),
        linha: None,
        mensagem: erro.to_string(),
        dica: None,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ErroCarregamento {
    #[error("{0}: erro de leitura: {1}")]
    Io(PathBuf, std::io::Error),
    #[error("{0}: arquivo sem front matter (esperado `---` no inicio)")]
    SemFrontMatter(PathBuf),
    #[error("{0}: front matter YAML invalido: {1}")]
    YamlInvalido(PathBuf, String),
    #[error("{0}: front matter nao corresponde ao esquema de {1:?}: {2}")]
    EsquemaInvalido(PathBuf, TipoArtefato, String),
}

impl ErroCarregamento {
    pub fn caminho(&self) -> &Path {
        match self {
            ErroCarregamento::Io(p, _) => p,
            ErroCarregamento::SemFrontMatter(p) => p,
            ErroCarregamento::YamlInvalido(p, _) => p,
            ErroCarregamento::EsquemaInvalido(p, _, _) => p,
        }
    }

    /// Erros irrecuperaveis de leitura/sintaxe YAML pedem o codigo de saida 3
    /// (T-05); um esquema invalido (ex.: campo obrigatorio ausente) e tratado
    /// como erro de validacao normal (codigo 1), pois o YAML em si e valido.
    pub fn e_erro_de_io(&self) -> bool {
        !matches!(self, ErroCarregamento::EsquemaInvalido(_, _, _))
    }
}

/// Resultado de carregar um unico arquivo: ou um documento, ou um erro que
/// nao deve interromper a varredura dos demais arquivos (T-33).
pub type ResultadoCarga = Result<Documento, ErroCarregamento>;

/// Varre `raiz` (tipicamente `docs/`) por arquivos `.md` dentro das pastas de
/// cada tipo (`us/`, `uc/`, `reqs/`, `ac/`, `adr/`) e carrega cada um.
pub fn carregar_diretorio(raiz: &Path) -> Vec<ResultadoCarga> {
    let mut resultados = Vec::new();
    for tipo in TipoArtefato::TODOS {
        let pasta = raiz.join(tipo.pasta());
        if !pasta.is_dir() {
            continue;
        }
        for entrada in WalkDir::new(&pasta)
            .min_depth(1)
            .max_depth(1)
            .sort_by_file_name()
            .into_iter()
            .filter_map(Result::ok)
        {
            let caminho = entrada.path();
            if caminho.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            resultados.push(carregar_arquivo(caminho, tipo));
        }
    }
    resultados
}

fn carregar_arquivo(caminho: &Path, tipo: TipoArtefato) -> ResultadoCarga {
    let conteudo =
        fs::read_to_string(caminho).map_err(|e| ErroCarregamento::Io(caminho.to_path_buf(), e))?;

    let (front_matter_texto, corpo) = dividir_front_matter(&conteudo)
        .ok_or_else(|| ErroCarregamento::SemFrontMatter(caminho.to_path_buf()))?;

    let bruto: BTreeMap<String, Spanned<serde_json::Value>> =
        serde_saphyr::from_str(front_matter_texto)
            .map_err(|e| ErroCarregamento::YamlInvalido(caminho.to_path_buf(), e.to_string()))?;

    let mut linha_por_chave = HashMap::with_capacity(bruto.len());
    let mut mapa_json = serde_json::Map::with_capacity(bruto.len());
    for (chave, valor) in &bruto {
        linha_por_chave.insert(chave.clone(), valor.referenced.line() as u32);
        mapa_json.insert(chave.clone(), valor.value.clone());
    }

    let conhecidos = campos_conhecidos(tipo);
    let chaves_desconhecidas: Vec<(String, Option<u32>)> = bruto
        .keys()
        .filter(|chave| !conhecidos.contains(&chave.as_str()))
        .map(|chave| (chave.clone(), linha_por_chave.get(chave).copied()))
        .collect();

    let valor_json = serde_json::Value::Object(mapa_json);
    let front_matter = construir_front_matter(tipo, valor_json).map_err(|e| {
        ErroCarregamento::EsquemaInvalido(caminho.to_path_buf(), tipo, e.to_string())
    })?;

    Ok(Documento {
        caminho: caminho.to_path_buf(),
        front_matter,
        corpo: corpo.to_string(),
        linha_por_chave,
        chaves_desconhecidas,
    })
}

pub(crate) fn construir_front_matter(
    tipo: TipoArtefato,
    valor: serde_json::Value,
) -> Result<FrontMatter, serde_json::Error> {
    Ok(match tipo {
        TipoArtefato::Us => FrontMatter::Us(serde_json::from_value::<UsFrontMatter>(valor)?),
        TipoArtefato::Uc => FrontMatter::Uc(serde_json::from_value::<UcFrontMatter>(valor)?),
        TipoArtefato::Req => FrontMatter::Req(serde_json::from_value::<ReqFrontMatter>(valor)?),
        TipoArtefato::Ac => FrontMatter::Ac(serde_json::from_value::<AcFrontMatter>(valor)?),
        TipoArtefato::Adr => FrontMatter::Adr(serde_json::from_value::<AdrFrontMatter>(valor)?),
    })
}

/// Separa `---\n<yaml>\n---\n<corpo>` em `(yaml, corpo)`. Retorna `None` se o
/// arquivo nao comecar com a cerca de front matter.
fn dividir_front_matter(conteudo: &str) -> Option<(&str, &str)> {
    let resto = conteudo.strip_prefix("---")?;
    let resto = resto
        .strip_prefix('\n')
        .or_else(|| resto.strip_prefix("\r\n"))?;
    let fim = encontrar_fechamento(resto)?;
    let (yaml, depois) = resto.split_at(fim);
    let corpo = depois
        .strip_prefix("---")
        .unwrap_or(depois)
        .trim_start_matches(['\r', '\n']);
    Some((yaml, corpo))
}

/// Encontra o indice de byte onde comeca a linha `---` de fechamento (uma
/// linha contendo soh `---`), procurando a partir do inicio de cada linha.
fn encontrar_fechamento(texto: &str) -> Option<usize> {
    let mut offset = 0usize;
    for linha in texto.split_inclusive('\n') {
        let aparada = linha.trim_end_matches(['\n', '\r']);
        if aparada == "---" {
            return Some(offset);
        }
        offset += linha.len();
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn divide_front_matter_simples() {
        let conteudo = "---\nid: US-0001\ntitulo: Teste\n---\n# Corpo\n";
        let (yaml, corpo) = dividir_front_matter(conteudo).unwrap();
        assert_eq!(yaml, "id: US-0001\ntitulo: Teste\n");
        assert_eq!(corpo, "# Corpo\n");
    }

    #[test]
    fn sem_front_matter_retorna_none() {
        assert!(dividir_front_matter("# so corpo\n").is_none());
    }

    #[test]
    fn carrega_us_minimo_com_linha_por_chave() {
        let dir = tempfile::tempdir().unwrap();
        let caminho_us = dir.path().join("us");
        fs::create_dir_all(&caminho_us).unwrap();
        let arquivo = caminho_us.join("US-0001-teste.md");
        fs::write(
            &arquivo,
            "---\nid: US-0001\ntitulo: Recuperar acesso\nstatus: aprovado\nversao: 1\nresponsavel: Fulano\n---\n\n# US-0001 — Recuperar acesso\n",
        )
        .unwrap();

        let doc = carregar_arquivo(&arquivo, TipoArtefato::Us).expect("deveria carregar");
        assert_eq!(doc.id(), "US-0001");
        assert_eq!(doc.linha_de("titulo"), Some(2));
        assert!(doc.chaves_desconhecidas.is_empty());
    }

    #[test]
    fn campo_desconhecido_e_reportado() {
        let dir = tempfile::tempdir().unwrap();
        let arquivo = dir.path().join("US-0001.md");
        fs::write(
            &arquivo,
            "---\nid: US-0001\ntitulo: X\nstatus: rascunho\nversao: 1\nresponsavel: F\ncampo_que_nao_existe: 1\n---\nCorpo\n",
        )
        .unwrap();
        let doc = carregar_arquivo(&arquivo, TipoArtefato::Us).unwrap();
        assert_eq!(doc.chaves_desconhecidas.len(), 1);
        assert_eq!(doc.chaves_desconhecidas[0].0, "campo_que_nao_existe");
    }

    #[test]
    fn yaml_invalido_nao_gera_panico() {
        let dir = tempfile::tempdir().unwrap();
        let arquivo = dir.path().join("US-0001.md");
        fs::write(&arquivo, "---\nid: [nao fecha\n---\ncorpo\n").unwrap();
        let resultado = carregar_arquivo(&arquivo, TipoArtefato::Us);
        assert!(matches!(
            resultado,
            Err(ErroCarregamento::YamlInvalido(_, _))
        ));
    }
}
