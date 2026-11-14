//! Linguagem de requisitos (T-23, T-24): analisa `## Enunciado`/`## Statement`
//! dos REQ em busca de termos vagos, ausencia de verbo normativo
//! (`deve`/`deveria`/`ira` em pt-br, `shall`/`should`/`will` em en-us), mais
//! de um verbo normativo (singularidade), e RNF sem numero no enunciado ou
//! na metrica. O idioma e detectado pelo cabecalho encontrado.

use deunicode::deunicode;
use regex::Regex;

use crate::i18n::Idioma;
use crate::modelo::{Diagnostico, Documento, FrontMatter, Nivel, TipoReq};

/// Termos vagos nativos (§5.9) em pt-br, comparados sem acento e sem
/// diferenciar maiusculas/minusculas.
pub const TERMOS_VAGOS_NATIVOS: &[&str] = &[
    "adequado",
    "adequadamente",
    "rapido",
    "rapidamente",
    "amigavel",
    "facil",
    "eficiente",
    "flexivel",
    "robusto",
    "etc",
    "no minimo possivel",
    "se possivel",
    "quando apropriado",
    "suportar",
    "e/ou",
    "aproximadamente",
    "sempre",
    "nunca",
    "todos",
    "qualquer",
];

/// Equivalentes em en-us de `TERMOS_VAGOS_NATIVOS`, usados quando o REQ foi
/// gerado em ingles (secao `## Statement`).
pub const TERMOS_VAGOS_NATIVOS_EN: &[&str] = &[
    "adequate",
    "adequately",
    "fast",
    "quickly",
    "user-friendly",
    "easy",
    "efficient",
    "flexible",
    "robust",
    "etc",
    "as much as possible",
    "if possible",
    "when appropriate",
    "support",
    "and/or",
    "approximately",
    "always",
    "never",
    "all",
    "any",
];

fn termos_vagos_nativos(idioma: Idioma) -> &'static [&'static str] {
    match idioma {
        Idioma::PtBr => TERMOS_VAGOS_NATIVOS,
        Idioma::EnUs => TERMOS_VAGOS_NATIVOS_EN,
    }
}

/// Verbos normativos reconhecidos por idioma: (verbo_1, verbo_2, verbo_3).
/// Em pt-br, `deve`/`deveria`/`ira`; em en-us, `shall`/`should`/`will`.
fn verbos_normativos(idioma: Idioma) -> (&'static str, &'static str, &'static str) {
    match idioma {
        Idioma::PtBr => ("deve", "deveria", "ira"),
        Idioma::EnUs => ("shall", "should", "will"),
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConfiguracaoLint {
    pub termos_vagos_extras: Vec<String>,
}

fn normalizar(texto: &str) -> String {
    deunicode(texto).to_lowercase()
}

/// Extrai o texto do enunciado e o idioma em que o REQ foi escrito, a partir
/// de qual cabecalho (`## Enunciado` ou `## Statement`) foi encontrado no
/// corpo. Pega o texto ate o proximo `## `/`### ` (ou o fim do corpo).
fn secao_enunciado(corpo: &str) -> Option<(&str, Idioma)> {
    for (titulo, idioma) in [
        ("## Enunciado", Idioma::PtBr),
        ("## Statement", Idioma::EnUs),
    ] {
        if let Some(inicio) = corpo.find(titulo) {
            let apos_titulo = inicio + titulo.len();
            let resto = &corpo[apos_titulo..];
            let fim = resto.find("\n#").unwrap_or(resto.len());
            return Some((resto[..fim].trim(), idioma));
        }
    }
    None
}

/// Um termo vago compilado uma unica vez: termos de uma palavra viram regex
/// com fronteira de palavra; termos com espaco ou `/` usam busca de
/// substring (fronteira de palavra nao faz sentido para eles).
enum Termo {
    Palavra(Regex),
    Frase(String),
}

fn compilar_termo(termo_normalizado: &str) -> Termo {
    if termo_normalizado.contains(' ') || termo_normalizado.contains('/') {
        Termo::Frase(termo_normalizado.to_string())
    } else {
        Termo::Palavra(Regex::new(&format!(r"\b{}\b", regex::escape(termo_normalizado))).unwrap())
    }
}

fn termo_presente(termo: &Termo, texto_normalizado: &str) -> bool {
    match termo {
        Termo::Palavra(regex) => regex.is_match(texto_normalizado),
        Termo::Frase(frase) => texto_normalizado.contains(frase.as_str()),
    }
}

fn regex_palavra(palavra: &str) -> Regex {
    Regex::new(&format!(r"\b{palavra}\b")).unwrap()
}

fn aviso(doc: &Documento, mensagem: String) -> Diagnostico {
    Diagnostico {
        nivel: Nivel::Aviso,
        regra: "LINT",
        arquivo: doc.caminho.clone(),
        linha: None,
        mensagem,
        dica: None,
    }
}

/// Monta a lista de termos vagos (nativos do idioma + extras da config) ja
/// compilados, uma unica vez por idioma pedido.
fn termos_vagos_para(idioma: Idioma, config: &ConfiguracaoLint) -> Vec<(String, Termo)> {
    termos_vagos_nativos(idioma)
        .iter()
        .map(|s| s.to_string())
        .chain(config.termos_vagos_extras.iter().cloned())
        .map(|termo| {
            let normalizado = normalizar(&termo);
            let compilado = compilar_termo(&normalizado);
            (termo, compilado)
        })
        .collect()
}

pub fn lint(docs: &[Documento], config: &ConfiguracaoLint) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();

    let termos_vagos_pt = termos_vagos_para(Idioma::PtBr, config);
    let termos_vagos_en = termos_vagos_para(Idioma::EnUs, config);

    for doc in docs {
        let FrontMatter::Req(req) = &doc.front_matter else {
            continue;
        };
        let Some((enunciado, idioma)) = secao_enunciado(&doc.corpo) else {
            continue;
        };
        let normalizado = normalizar(enunciado);

        let termos_vagos = match idioma {
            Idioma::PtBr => &termos_vagos_pt,
            Idioma::EnUs => &termos_vagos_en,
        };
        for (termo, compilado) in termos_vagos {
            if termo_presente(compilado, &normalizado) {
                diagnosticos.push(aviso(doc, format!("enunciado usa termo vago '{termo}'")));
            }
        }

        let (verbo_1, verbo_2, verbo_3) = verbos_normativos(idioma);
        let regex_verbo_1 = regex_palavra(verbo_1);
        let regex_verbo_2 = regex_palavra(verbo_2);
        let regex_verbo_3 = regex_palavra(verbo_3);

        let tem_verbo_1 = regex_verbo_1.is_match(&normalizado);
        let tem_verbo_2 = regex_verbo_2.is_match(&normalizado);
        let tem_verbo_3 = regex_verbo_3.is_match(&normalizado);
        if !tem_verbo_1 && !tem_verbo_2 && !tem_verbo_3 {
            diagnosticos.push(aviso(
                doc,
                format!("enunciado sem verbo normativo ('{verbo_1}', '{verbo_2}' ou '{verbo_3}')"),
            ));
        }

        let ocorrencias_verbo_1 = regex_verbo_1.find_iter(&normalizado).count();
        if ocorrencias_verbo_1 > 1 {
            diagnosticos.push(aviso(
                doc,
                format!("enunciado usa '{verbo_1}' {ocorrencias_verbo_1} vezes (provavel violacao de singularidade)"),
            ));
        }

        if matches!(req.tipo, TipoReq::NaoFuncional) {
            let tem_numero_enunciado = enunciado.chars().any(|c| c.is_ascii_digit());
            let tem_numero_metrica = req
                .metrica
                .as_ref()
                .map(|m| m.alvo.chars().any(|c| c.is_ascii_digit()))
                .unwrap_or(false);
            if !tem_numero_enunciado && !tem_numero_metrica {
                diagnosticos.push(aviso(
                    doc,
                    "RNF sem numero no enunciado nem em 'metrica.alvo'".to_string(),
                ));
            }
        }
    }

    diagnosticos
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    fn validar_req(corpo_enunciado: &str, nf: bool) -> Vec<Diagnostico> {
        let dir = tempfile::tempdir().unwrap();
        let tipo = if nf {
            "nao_funcional\ncategoria: seguranca\nmetrica:\n  alvo: \"sem numero\""
        } else {
            "funcional"
        };
        let conteudo = format!(
            "---\nid: REQ-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: {tipo}\norigem: [US-0001]\n---\n\n## Enunciado\n\n{corpo_enunciado}\n\n## Justificativa\n\nPorque sim.\n"
        );
        let caminho = dir.path().join("reqs");
        fs::create_dir_all(&caminho).unwrap();
        fs::write(caminho.join("REQ-0001.md"), conteudo).unwrap();
        let docs: Vec<Documento> = carregar_diretorio(dir.path())
            .into_iter()
            .map(Result::unwrap)
            .collect();
        lint(&docs, &ConfiguracaoLint::default())
    }

    #[test]
    fn detecta_termo_vago() {
        let diagnosticos = validar_req("O sistema deve responder rapidamente.", false);
        assert!(
            diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("rapidamente"))
        );
    }

    #[test]
    fn detecta_termo_vago_sem_acento_e_maiuscula() {
        let diagnosticos = validar_req("O sistema deve ser FLEXÍVEL.", false);
        assert!(diagnosticos.iter().any(|d| d.mensagem.contains("flexivel")));
    }

    #[test]
    fn detecta_falta_de_verbo_normativo() {
        let diagnosticos = validar_req("O sistema envia o relatorio.", false);
        assert!(
            diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("verbo normativo"))
        );
    }

    #[test]
    fn detecta_mais_de_um_deve() {
        let diagnosticos = validar_req("O sistema deve responder e deve registrar log.", false);
        assert!(
            diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("singularidade"))
        );
    }

    #[test]
    fn rnf_sem_numero_gera_aviso() {
        let diagnosticos = validar_req("O sistema deve ser seguro.", true);
        assert!(
            diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("sem numero"))
        );
    }

    #[test]
    fn rnf_com_numero_no_enunciado_nao_gera_aviso_de_numero() {
        let diagnosticos = validar_req("O sistema deve responder em ate 2 segundos.", true);
        assert!(
            !diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("sem numero"))
        );
    }

    #[test]
    fn enunciado_limpo_nao_gera_diagnosticos() {
        let diagnosticos = validar_req(
            "Quando o usuario solicitar o relatorio, o sistema deve envia-lo em ate 5 segundos.",
            true,
        );
        assert!(diagnosticos.is_empty(), "{diagnosticos:#?}");
    }

    fn validar_req_en(corpo_statement: &str, nf: bool) -> Vec<Diagnostico> {
        let dir = tempfile::tempdir().unwrap();
        let tipo = if nf {
            "nao_funcional\ncategoria: seguranca\nmetrica:\n  alvo: \"no number\""
        } else {
            "funcional"
        };
        let conteudo = format!(
            "---\nid: REQ-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: {tipo}\norigem: [US-0001]\n---\n\n## Statement\n\n{corpo_statement}\n\n## Rationale\n\nBecause.\n"
        );
        let caminho = dir.path().join("reqs");
        fs::create_dir_all(&caminho).unwrap();
        fs::write(caminho.join("REQ-0001.md"), conteudo).unwrap();
        let docs: Vec<Documento> = carregar_diretorio(dir.path())
            .into_iter()
            .map(Result::unwrap)
            .collect();
        lint(&docs, &ConfiguracaoLint::default())
    }

    #[test]
    fn en_us_detecta_termo_vago() {
        let diagnosticos = validar_req_en("The system shall respond quickly.", false);
        assert!(diagnosticos.iter().any(|d| d.mensagem.contains("quickly")));
    }

    #[test]
    fn en_us_detecta_falta_de_verbo_normativo() {
        let diagnosticos = validar_req_en("The system sends the report.", false);
        assert!(
            diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("verbo normativo"))
        );
    }

    #[test]
    fn en_us_detecta_mais_de_um_shall() {
        let diagnosticos =
            validar_req_en("The system shall respond and shall log the request.", false);
        assert!(
            diagnosticos
                .iter()
                .any(|d| d.mensagem.contains("singularidade"))
        );
    }

    #[test]
    fn en_us_enunciado_limpo_nao_gera_diagnosticos() {
        let diagnosticos = validar_req_en(
            "When the user requests the report, the system shall send it within 5 seconds.",
            true,
        );
        assert!(diagnosticos.is_empty(), "{diagnosticos:#?}");
    }
}
