//! Leitura e validacao de "scan documents" do CoreSPT (`docsdog-spec`):
//! relacoes `source -> predicate -> target` extraidas de codigo-fonte por
//! ferramentas externas (ex.: um extrator por linguagem), que `docsdog scan`
//! cruza com os artefatos US/UC/REQ/ADR ja carregados de `docs/`.
//!
//! Nucleo puro (T-02b): le os arquivos de scan (igual `carregar.rs` ja le
//! `docs/*.md`), nao escreve nada em disco.
//!
//! AC fica fora deste cruzamento: o vinculo codigo<->teste de aceite
//! continua so por `AC.teste_ref`, sem duplicar mecanismo.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;
use serde::Deserialize;

use crate::modelo::{Diagnostico, Documento, Nivel, TipoArtefato};
use crate::validar::construir_indice;

// ── Carregamento de arquivos de scan ───────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ScanDocument {
    #[allow(dead_code)]
    pub version: String,
    pub relationships: Vec<serde_json::Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroEscanear {
    #[error("{0}: erro de leitura: {1}")]
    Io(PathBuf, std::io::Error),
    #[error("{0}: JSON invalido: {1}")]
    JsonInvalido(PathBuf, String),
}

impl ErroEscanear {
    pub fn caminho(&self) -> &Path {
        match self {
            ErroEscanear::Io(p, _) => p,
            ErroEscanear::JsonInvalido(p, _) => p,
        }
    }

    /// Todo erro deste tipo e de I/O ou JSON malformado (T-05: codigo 3).
    pub fn e_erro_de_io(&self) -> bool {
        true
    }
}

/// Converte uma falha de carregamento de scan em diagnostico, no mesmo
/// formato de `carregar::diagnostico_de_erro` (T-33: um arquivo ruim nao
/// impede o processamento dos demais).
pub fn diagnostico_de_erro(erro: &ErroEscanear) -> Diagnostico {
    Diagnostico {
        nivel: Nivel::Erro,
        regra: "IO",
        arquivo: erro.caminho().to_path_buf(),
        linha: None,
        mensagem: erro.to_string(),
        dica: None,
    }
}

/// Le e desserializa um scan document (T-02b: I/O de leitura permitido no
/// nucleo, so a escrita fica na CLI).
pub fn carregar_arquivo(caminho: &Path) -> Result<ScanDocument, ErroEscanear> {
    let texto =
        fs::read_to_string(caminho).map_err(|e| ErroEscanear::Io(caminho.to_path_buf(), e))?;
    serde_json::from_str(&texto)
        .map_err(|e| ErroEscanear::JsonInvalido(caminho.to_path_buf(), e.to_string()))
}

// ── Relacionamento tipado e padroes do relationship.schema.json ───────

#[derive(Debug, Deserialize)]
struct Relacionamento {
    source: String,
    predicate: String,
    target: String,
}

fn regex_source() -> &'static Regex {
    static CELULA: OnceLock<Regex> = OnceLock::new();
    CELULA.get_or_init(|| Regex::new(r"^[a-z][a-z0-9+.-]*://.+#L[0-9]+(:C[0-9]+)?$").unwrap())
}

fn regex_predicate() -> &'static Regex {
    static CELULA: OnceLock<Regex> = OnceLock::new();
    CELULA.get_or_init(|| Regex::new(r"^[a-z][a-z0-9-]*$").unwrap())
}

/// Checagem minima de `target` (RC1): so exige o formato geral
/// `namespace:resto` (§5 do CoreSPT). O padrao estrito de 3 partes
/// (`namespace:kind:id`) do `relationship.schema.json` so e cobravel do
/// namespace `docsdog:`, que e o unico que este cruzamento interpreta — a
/// propria especificacao (§8) mostra exemplos de namespace externo com
/// so 2 partes (ex. `jira:ERP-123`), e diz explicitamente que nao os
/// interpreta, entao nao faz sentido este cruzamento ser mais estrito
/// que a spec com eles.
fn regex_target_minimo() -> &'static Regex {
    static CELULA: OnceLock<Regex> = OnceLock::new();
    CELULA.get_or_init(|| Regex::new(r"^[a-z][a-z0-9-]*:.+$").unwrap())
}

/// `kind` do namespace `docsdog:` (§7 da especificacao CoreSPT) que tem
/// equivalente direto no padrao SDD. Os demais kinds (rule, event, command,
/// query, aggregate, entity, api, database/table/view/index,
/// queue/topic/bucket/lambda, rfc/iso/soc2) sao validos pelo CoreSPT mas
/// nao sao cruzados contra `docs/` (ignorados, sem diagnostico). AC
/// tambem fica fora: o vinculo codigo<->teste de aceite e so via
/// `AC.teste_ref`.
fn tipo_para_kind(kind: &str) -> Option<TipoArtefato> {
    match kind {
        "usecase" => Some(TipoArtefato::Uc),
        "requirement" => Some(TipoArtefato::Req),
        "adr" => Some(TipoArtefato::Adr),
        "userstory" => Some(TipoArtefato::Us),
        _ => None,
    }
}

fn regex_id_para(prefixo: &str) -> Regex {
    Regex::new(&format!(r"^{prefixo}-\d{{4}}$")).unwrap()
}

fn erro(regra: &'static str, arquivo: &Path, mensagem: String) -> Diagnostico {
    Diagnostico {
        nivel: Nivel::Erro,
        regra,
        arquivo: arquivo.to_path_buf(),
        linha: None,
        mensagem,
        dica: None,
    }
}

fn aviso(regra: &'static str, doc: &Documento, mensagem: String) -> Diagnostico {
    Diagnostico {
        nivel: Nivel::Aviso,
        regra,
        arquivo: doc.caminho.clone(),
        linha: None,
        mensagem,
        dica: None,
    }
}

/// Uma relacao codigo -> artefato extraida de um scan, ja resolvida contra
/// `docs/` (so inclui alvos `docsdog:` de tipo cruzavel e ID existente).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct VinculoCodigo {
    pub artefato: String,
    pub source: String,
    pub predicate: String,
    pub scan: PathBuf,
}

/// Lista os vinculos de codigo de cada artefato, para exibicao (GUI). Ignora
/// em silencio o que `escanear` reportaria como diagnostico.
pub fn vinculos_de_codigo(
    docs: &[Documento],
    scans: &[(PathBuf, ScanDocument)],
) -> Vec<VinculoCodigo> {
    let indice = construir_indice(docs);
    let mut vinculos = Vec::new();
    for (caminho, scan) in scans {
        for item in &scan.relationships {
            let Ok(r) = serde_json::from_value::<Relacionamento>(item.clone()) else {
                continue;
            };
            let mut partes = r.target.splitn(3, ':');
            if partes.next() != Some("docsdog") {
                continue;
            }
            let (Some(kind), Some(id)) = (partes.next(), partes.next()) else {
                continue;
            };
            if tipo_para_kind(kind).is_none() || !indice.contains_key(id) {
                continue;
            }
            vinculos.push(VinculoCodigo {
                artefato: id.to_string(),
                source: r.source,
                predicate: r.predicate,
                scan: caminho.clone(),
            });
        }
    }
    vinculos.sort_by(|a, b| (&a.artefato, &a.source).cmp(&(&b.artefato, &b.source)));
    vinculos
}

/// Cruza as relacoes de todos os `scans` contra os artefatos ja carregados
/// de `docs/` (RC1-RC4, ver `SPEC-padrao-docs-sdd.md`).
pub fn escanear(docs: &[Documento], scans: &[(PathBuf, ScanDocument)]) -> Vec<Diagnostico> {
    let indice = construir_indice(docs);
    let mut diagnosticos = Vec::new();
    let mut cobertos: HashSet<String> = HashSet::new();

    for (caminho, scan) in scans {
        for (posicao, item) in scan.relationships.iter().enumerate() {
            let relacao = match serde_json::from_value::<Relacionamento>(item.clone()) {
                Ok(r) => r,
                Err(e) => {
                    diagnosticos.push(erro(
                        "RC1",
                        caminho,
                        format!("relacao #{posicao} malformada: {e}"),
                    ));
                    continue;
                }
            };

            let mut invalida = false;
            if !regex_source().is_match(&relacao.source) {
                diagnosticos.push(erro(
                    "RC1",
                    caminho,
                    format!(
                        "relacao #{posicao}: 'source' nao bate o formato esperado ({})",
                        relacao.source
                    ),
                ));
                invalida = true;
            }
            if !regex_predicate().is_match(&relacao.predicate) {
                diagnosticos.push(erro(
                    "RC1",
                    caminho,
                    format!(
                        "relacao #{posicao}: 'predicate' nao bate o formato esperado ({})",
                        relacao.predicate
                    ),
                ));
                invalida = true;
            }
            if !regex_target_minimo().is_match(&relacao.target) {
                diagnosticos.push(erro(
                    "RC1",
                    caminho,
                    format!(
                        "relacao #{posicao}: 'target' nao bate o formato esperado ({})",
                        relacao.target
                    ),
                ));
                invalida = true;
            }
            if invalida {
                continue;
            }

            let mut partes = relacao.target.splitn(3, ':');
            let namespace = partes.next().unwrap_or_default();
            let kind = partes.next().unwrap_or_default();
            let identificador = partes.next().unwrap_or_default();

            if namespace != "docsdog" {
                // Namespace externo (jira:, github:, ...): CoreSPT exige
                // ignorar namespaces desconhecidos, sem diagnostico.
                continue;
            }

            if kind.is_empty() || identificador.is_empty() {
                diagnosticos.push(erro(
                    "RC2",
                    caminho,
                    format!(
                        "relacao #{posicao}: target '{}' incompleto, esperado 'docsdog:<kind>:<id>'",
                        relacao.target
                    ),
                ));
                continue;
            }

            let Some(tipo) = tipo_para_kind(kind) else {
                // Kind valido do CoreSPT sem equivalente local (event,
                // rule, api, ...): tambem ignorado, sem diagnostico.
                continue;
            };

            if !regex_id_para(tipo.prefixo()).is_match(identificador) {
                diagnosticos.push(erro(
                    "RC2",
                    caminho,
                    format!(
                        "relacao #{posicao}: target '{}' nao bate o formato de id esperado para {} ({}-NNNN)",
                        relacao.target,
                        tipo.prefixo(),
                        tipo.prefixo()
                    ),
                ));
                continue;
            }

            match indice.get(identificador) {
                None => diagnosticos.push(erro(
                    "RC3",
                    caminho,
                    format!(
                        "relacao #{posicao}: target '{}' referencia '{identificador}', que nao existe em docs/ (fonte: {})",
                        relacao.target, relacao.source
                    ),
                )),
                Some(_) => {
                    cobertos.insert(identificador.to_string());
                }
            }
        }
    }

    for doc in docs {
        if !matches!(
            doc.tipo(),
            TipoArtefato::Us | TipoArtefato::Uc | TipoArtefato::Req | TipoArtefato::Adr
        ) {
            continue;
        }
        if !doc.front_matter.status().ativo() {
            continue;
        }
        if !cobertos.contains(doc.id()) {
            diagnosticos.push(aviso(
                "RC4",
                doc,
                "artefato ativo sem nenhuma relacao de codigo apontando pra ele (neste conjunto de scans)".to_string(),
            ));
        }
    }

    diagnosticos
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    fn docs_fixture(arquivos: &[(&str, &str)]) -> Vec<Documento> {
        let dir = tempfile::tempdir().unwrap();
        for (relativo, conteudo) in arquivos {
            let caminho = dir.path().join(relativo);
            fs::create_dir_all(caminho.parent().unwrap()).unwrap();
            fs::write(&caminho, conteudo).unwrap();
        }
        carregar_diretorio(dir.path())
            .into_iter()
            .map(Result::unwrap)
            .collect()
    }

    const US_0001: &str = "---\nid: US-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\n---\n\n**Como** eu\n**Quero** X\n**Para** Y\n\n## Contexto\n\nX.\n";
    const REQ_0001: &str = "---\nid: REQ-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [US-0001]\n---\n\n## Enunciado\n\nO sistema deve X.\n\n## Justificativa\n\nX.\n";

    fn scan_de(relacionamentos_json: &str) -> ScanDocument {
        let texto = format!(r#"{{"version": "0.1", "relationships": {relacionamentos_json}}}"#);
        serde_json::from_str(&texto).unwrap()
    }

    #[test]
    fn relacao_malformada_gera_rc1() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de(
            r#"[{"source": "nao e um source valido", "predicate": "implements", "target": "docsdog:userstory:US-0001"}]"#,
        );
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(diagnosticos.iter().any(|d| d.regra == "RC1"));
    }

    #[test]
    fn id_fora_do_formato_gera_rc2() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de(
            r#"[{"source": "rust://src/a.rs#L1", "predicate": "implements", "target": "docsdog:userstory:US-1"}]"#,
        );
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(diagnosticos.iter().any(|d| d.regra == "RC2"));
    }

    #[test]
    fn id_inexistente_gera_rc3() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de(
            r#"[{"source": "rust://src/a.rs#L1", "predicate": "implements", "target": "docsdog:userstory:US-0099"}]"#,
        );
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(diagnosticos.iter().any(|d| d.regra == "RC3"));
    }

    #[test]
    fn artefato_ativo_sem_cobertura_gera_rc4() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de("[]");
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(diagnosticos.iter().any(|d| d.regra == "RC4"));
    }

    #[test]
    fn kind_nao_mapeado_e_ignorado_sem_diagnostico() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de(
            r#"[{"source": "rust://src/a.rs#L1", "predicate": "emits", "target": "docsdog:event:InvoiceCreated"}]"#,
        );
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(!diagnosticos.iter().any(|d| d.regra.starts_with("RC1")
            || d.regra.starts_with("RC2")
            || d.regra.starts_with("RC3")));
    }

    #[test]
    fn namespace_externo_e_ignorado_sem_diagnostico() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de(
            r#"[{"source": "rust://src/a.rs#L1", "predicate": "traces-to", "target": "jira:ERP-123"}]"#,
        );
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(
            !diagnosticos
                .iter()
                .any(|d| d.regra == "RC1" || d.regra == "RC2" || d.regra == "RC3")
        );
    }

    #[test]
    fn cenario_totalmente_coberto_nao_gera_diagnosticos() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001), ("reqs/REQ-0001.md", REQ_0001)]);
        let scan = scan_de(
            r#"[
                {"source": "rust://src/a.rs#L1", "predicate": "implements", "target": "docsdog:userstory:US-0001"},
                {"source": "rust://src/a.rs#L2", "predicate": "requires", "target": "docsdog:requirement:REQ-0001"}
            ]"#,
        );
        let diagnosticos = escanear(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert!(diagnosticos.is_empty(), "{diagnosticos:#?}");
    }

    #[test]
    fn vinculos_listam_so_alvos_resolvidos() {
        let docs = docs_fixture(&[("us/US-0001.md", US_0001)]);
        let scan = scan_de(
            r#"[
                {"source": "rust://src/a.rs#L1", "predicate": "implements", "target": "docsdog:userstory:US-0001"},
                {"source": "rust://src/a.rs#L2", "predicate": "requires", "target": "docsdog:requirement:REQ-0009"},
                {"source": "rust://src/a.rs#L3", "predicate": "emits", "target": "docsdog:event:Foo"}
            ]"#,
        );
        let v = vinculos_de_codigo(&docs, &[(PathBuf::from("scan.json"), scan)]);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].artefato, "US-0001");
        assert_eq!(v[0].source, "rust://src/a.rs#L1");
    }
}
