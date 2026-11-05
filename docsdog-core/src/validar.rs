//! Regras de consistencia R1-R8 (§4.2). R9-R14 entram no M4.

use std::collections::HashMap;

use regex::Regex;
use std::sync::OnceLock;

use crate::modelo::{
    CATEGORIAS_RNF_NATIVAS, Diagnostico, Documento, Escopo, FrontMatter, Nivel, Status,
    TipoArtefato, TipoReq, relacao_por_campo,
};
use crate::rastrear::{IndiceRelacoes, encontrar_ciclo};

/// Opcoes de validacao vindas de `docs/.spec.yaml` (`config::Config::para_validacao`).
#[derive(Debug, Clone, Default)]
pub struct ConfiguracaoValidacao {
    pub categorias_extras: Vec<String>,
    /// Pares `(id, regra)` cujos diagnosticos sao suprimidos (T-24).
    pub ignorar: Vec<(String, String)>,
}

impl ConfiguracaoValidacao {
    fn ignorado(&self, id: &str, regra: &str) -> bool {
        self.ignorar.iter().any(|(i, r)| i == id && r == regra)
    }
}

impl ConfiguracaoValidacao {
    fn categoria_valida(&self, categoria: &str) -> bool {
        CATEGORIAS_RNF_NATIVAS.contains(&categoria)
            || self.categorias_extras.iter().any(|c| c == categoria)
    }
}

fn regex_id() -> &'static Regex {
    static CELULA: OnceLock<Regex> = OnceLock::new();
    CELULA.get_or_init(|| Regex::new(r"^(UH|UC|REQ|AC|ADR)-\d{4}$").unwrap())
}

fn erro(
    regra: &'static str,
    doc: &Documento,
    linha: Option<u32>,
    mensagem: String,
    dica: Option<String>,
) -> Diagnostico {
    Diagnostico {
        nivel: Nivel::Erro,
        regra,
        arquivo: doc.caminho.clone(),
        linha,
        mensagem,
        dica,
    }
}

fn aviso(
    regra: &'static str,
    doc: &Documento,
    linha: Option<u32>,
    mensagem: String,
    dica: Option<String>,
) -> Diagnostico {
    Diagnostico {
        nivel: Nivel::Aviso,
        regra,
        arquivo: doc.caminho.clone(),
        linha,
        mensagem,
        dica,
    }
}

/// Executa R1-R8 contra o conjunto de documentos ja carregados com sucesso.
/// (Falhas de carregamento — YAML invalido, esquema invalido — sao reportadas
/// separadamente por quem chama `carregar::carregar_diretorio`.)
pub fn validar(docs: &[Documento], config: &ConfiguracaoValidacao) -> Vec<Diagnostico> {
    let indice = construir_indice(docs);
    let mut diagnosticos = Vec::new();

    diagnosticos.extend(r1_identificacao(docs));
    diagnosticos.extend(r2_referencias(docs, &indice));
    diagnosticos.extend(r3_req_tem_origem(docs));
    diagnosticos.extend(r4_req_verificado_por_ac(docs));
    diagnosticos.extend(r5_rnf_categoria_metrica(docs, config));
    diagnosticos.extend(r6_rnf_escopo_restringe(docs));
    diagnosticos.extend(r7_uh_aprovado_origina(docs, &indice));
    diagnosticos.extend(r8_uc_tem_historias(docs));
    diagnosticos.extend(r9_ativo_referencia_inativo(docs, &indice));
    diagnosticos.extend(r10_restringe_categoria_campo_desconhecido(docs));
    diagnosticos.extend(r11_ciclos(docs));
    diagnosticos.extend(r12_secoes_obrigatorias(docs));
    diagnosticos.extend(r13_req_verificado_com_ac_nao_verificado(docs));
    diagnosticos.extend(r14_status_adiantado(docs, &indice));

    let id_por_arquivo: HashMap<&std::path::Path, &str> =
        docs.iter().map(|d| (d.caminho.as_path(), d.id())).collect();
    diagnosticos.retain(|d| {
        id_por_arquivo
            .get(d.arquivo.as_path())
            .is_none_or(|id| !config.ignorado(id, d.regra))
    });

    diagnosticos.sort_by(|a, b| a.arquivo.cmp(&b.arquivo).then(a.regra.cmp(b.regra)));
    diagnosticos
}

pub fn construir_indice(docs: &[Documento]) -> HashMap<&str, &Documento> {
    let mut indice = HashMap::new();
    for doc in docs {
        // Em caso de ID duplicado, o indice fica com uma das ocorrencias; R1
        // ja denuncia a duplicata separadamente, e R2 so precisa saber se o
        // ID *existe* em algum lugar.
        indice.entry(doc.id()).or_insert(doc);
    }
    indice
}

// ── R1: identificacao ────────────────────────────────────────────────

fn r1_identificacao(docs: &[Documento]) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();

    // Formato, prefixo coerente com a pasta/tipo.
    for doc in docs {
        let id = doc.id();
        if !regex_id().is_match(id) {
            diagnosticos.push(erro(
                "R1",
                doc,
                doc.linha_de("id"),
                format!("id '{id}' nao bate com o formato esperado (ex.: UH-0001)"),
                Some(
                    "Use o formato PREFIXO-NNNN, com o prefixo do tipo (UH, UC, REQ, AC, ADR)."
                        .into(),
                ),
            ));
            continue;
        }
        let prefixo_esperado = doc.tipo().prefixo();
        if !id.starts_with(&format!("{prefixo_esperado}-")) {
            diagnosticos.push(erro(
                "R1",
                doc,
                doc.linha_de("id"),
                format!("id '{id}' tem prefixo incompativel com a pasta ({prefixo_esperado} esperado)"),
                Some(format!("Corrija o id para comecar com '{prefixo_esperado}-', ou mova o arquivo para a pasta correta.")),
            ));
        }

        let stem = doc
            .caminho
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let nome_ok = stem == id || stem.starts_with(&format!("{id}-"));
        if !nome_ok {
            diagnosticos.push(erro(
                "R1",
                doc,
                None,
                format!("nome do arquivo '{stem}' nao comeca pelo id '{id}'"),
                Some("Renomeie o arquivo para 'ID.md' ou 'ID-slug.md'.".into()),
            ));
        }
    }

    // Duplicatas de ID.
    let mut por_id: HashMap<&str, Vec<&Documento>> = HashMap::new();
    for doc in docs {
        por_id.entry(doc.id()).or_default().push(doc);
    }
    for (id, ocorrencias) in por_id {
        if ocorrencias.len() < 2 {
            continue;
        }
        for doc in &ocorrencias {
            let outros: Vec<String> = ocorrencias
                .iter()
                .filter(|o| o.caminho != doc.caminho)
                .map(|o| o.caminho.display().to_string())
                .collect();
            diagnosticos.push(erro(
                "R1",
                doc,
                doc.linha_de("id"),
                format!(
                    "id '{id}' duplicado, tambem usado em: {}",
                    outros.join(", ")
                ),
                Some("IDs nunca sao reutilizados nem compartilhados entre arquivos (§3.2).".into()),
            ));
        }
    }

    diagnosticos
}

// ── R2: referencias ──────────────────────────────────────────────────

fn r2_referencias(docs: &[Documento], indice: &HashMap<&str, &Documento>) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        for (campo, ids) in doc.front_matter.relacoes_saida() {
            let Some(relacao) = relacao_por_campo(campo) else {
                continue;
            };
            let linha = doc.linha_de(campo);
            for id_ref in ids.iter().copied() {
                if id_ref == doc.id() {
                    diagnosticos.push(erro(
                        "R2",
                        doc,
                        linha,
                        format!("campo '{campo}' nao pode se auto-referenciar ({id_ref})"),
                        None,
                    ));
                    continue;
                }
                match indice.get(id_ref) {
                    None => diagnosticos.push(erro(
                        "R2",
                        doc,
                        linha,
                        format!("campo '{campo}' referencia '{id_ref}', que nao existe"),
                        Some(format!(
                            "Crie o artefato '{id_ref}' ou corrija a referencia."
                        )),
                    )),
                    Some(alvo) => {
                        if !relacao.destinos.contains(&alvo.tipo()) {
                            let permitidos: Vec<&str> =
                                relacao.destinos.iter().map(|t| t.prefixo()).collect();
                            diagnosticos.push(erro(
                                "R2",
                                doc,
                                linha,
                                format!(
                                    "campo '{campo}' referencia '{id_ref}', do tipo {:?}, mas so aceita: {}",
                                    alvo.tipo(),
                                    permitidos.join(", ")
                                ),
                                None,
                            ));
                        }
                    }
                }
            }
        }
    }
    diagnosticos
}

// ── R3: REQ tem origem ───────────────────────────────────────────────

fn r3_req_tem_origem(docs: &[Documento]) -> Vec<Diagnostico> {
    docs.iter()
        .filter_map(|doc| match &doc.front_matter {
            FrontMatter::Req(req) if req.origem.is_empty() => Some(erro(
                "R3",
                doc,
                doc.linha_de("origem"),
                "REQ sem nenhuma 'origem' declarada".into(),
                Some("Todo requisito precisa originar de pelo menos uma UH ou UC (§5.2.6).".into()),
            )),
            _ => None,
        })
        .collect()
}

// ── R4: REQ ativo verificado por AC ativo ────────────────────────────

fn r4_req_verificado_por_ac(docs: &[Documento]) -> Vec<Diagnostico> {
    let mut verificadores_ativos: HashMap<&str, usize> = HashMap::new();
    for doc in docs {
        if let FrontMatter::Ac(ac) = &doc.front_matter
            && doc.front_matter.status().ativo()
        {
            for req_id in &ac.verifica {
                *verificadores_ativos.entry(req_id.as_str()).or_insert(0) += 1;
            }
        }
    }

    docs.iter()
        .filter_map(|doc| match &doc.front_matter {
            FrontMatter::Req(_) if doc.front_matter.status().ativo() => {
                let coberto = verificadores_ativos.get(doc.id()).copied().unwrap_or(0) > 0;
                if coberto {
                    None
                } else {
                    Some(erro(
                        "R4",
                        doc,
                        None,
                        "REQ ativo sem nenhum AC ativo que o verifique".into(),
                        Some("Crie um AC com 'verifica' apontando para este requisito.".into()),
                    ))
                }
            }
            _ => None,
        })
        .collect()
}

// ── R5: RNF categoria + metrica.alvo ─────────────────────────────────

fn r5_rnf_categoria_metrica(
    docs: &[Documento],
    config: &ConfiguracaoValidacao,
) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        let FrontMatter::Req(req) = &doc.front_matter else {
            continue;
        };
        if !matches!(req.tipo, TipoReq::NaoFuncional) {
            continue;
        }
        match &req.categoria {
            None => diagnosticos.push(erro(
                "R5",
                doc,
                doc.linha_de("categoria"),
                "RNF sem 'categoria'".into(),
                Some("Informe uma categoria nativa (§3.6) ou extra via docs/.spec.yaml.".into()),
            )),
            Some(categoria) if !config.categoria_valida(categoria) => diagnosticos.push(erro(
                "R5",
                doc,
                doc.linha_de("categoria"),
                format!("categoria '{categoria}' nao e reconhecida"),
                Some("Use uma categoria nativa (§3.6) ou declare-a em 'categorias_extras' no docs/.spec.yaml.".into()),
            )),
            Some(_) => {}
        }

        let alvo_vazio = req
            .metrica
            .as_ref()
            .map(|m| m.alvo.trim().is_empty())
            .unwrap_or(true);
        if alvo_vazio {
            diagnosticos.push(erro(
                "R5",
                doc,
                doc.linha_de("metrica"),
                "RNF sem 'metrica.alvo' (ou sem 'metrica')".into(),
                Some("RNF precisa de uma metrica com alvo mensuravel (§9.6.14).".into()),
            ));
        }
    }
    diagnosticos
}

// ── R6: RNF escopo local exige restringe; global nao tem restringe ───

fn r6_rnf_escopo_restringe(docs: &[Documento]) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        let FrontMatter::Req(req) = &doc.front_matter else {
            continue;
        };
        if !matches!(req.tipo, TipoReq::NaoFuncional) {
            continue;
        }
        let escopo = req.escopo.unwrap_or(Escopo::Local);
        match escopo {
            Escopo::Local if req.restringe.is_empty() => diagnosticos.push(erro(
                "R6",
                doc,
                doc.linha_de("restringe"),
                "RNF de escopo local sem nenhum 'restringe'".into(),
                Some("RNF local precisa restringir pelo menos um REQ funcional ou UC (§5.2.8.3 nota 1), ou declare escopo: global.".into()),
            )),
            Escopo::Global if !req.restringe.is_empty() => diagnosticos.push(erro(
                "R6",
                doc,
                doc.linha_de("restringe"),
                "RNF de escopo global nao deveria ter 'restringe'".into(),
                Some("RNF global se aplica a todo o sistema; remova 'restringe' ou mude o escopo para local.".into()),
            )),
            _ => {}
        }
    }
    diagnosticos
}

// ── R7: UH aprovado/implementado/verificado origina >=1 REQ ──────────

fn r7_uh_aprovado_origina(
    docs: &[Documento],
    indice: &HashMap<&str, &Documento>,
) -> Vec<Diagnostico> {
    let req_origina_diretamente = |uh_id: &str| {
        docs.iter().any(|doc| match &doc.front_matter {
            FrontMatter::Req(req) => req.origem.iter().any(|o| o == uh_id),
            _ => false,
        })
    };
    let req_origina_via_uc = |uh_id: &str| {
        docs.iter().any(|doc| match &doc.front_matter {
            FrontMatter::Req(req) => req.origem.iter().any(|origem_id| {
                indice
                    .get(origem_id.as_str())
                    .map(|alvo| match &alvo.front_matter {
                        FrontMatter::Uc(uc) => uc.historias.iter().any(|h| h == uh_id),
                        _ => false,
                    })
                    .unwrap_or(false)
            }),
            _ => false,
        })
    };

    docs.iter()
        .filter_map(|doc| {
            let FrontMatter::Uh(_) = &doc.front_matter else { return None };
            let elegivel = matches!(
                doc.front_matter.status(),
                Status::Aprovado | Status::Implementado | Status::Verificado
            );
            if !elegivel {
                return None;
            }
            let id = doc.id();
            if req_origina_diretamente(id) || req_origina_via_uc(id) {
                None
            } else {
                Some(erro(
                    "R7",
                    doc,
                    None,
                    format!("UH com status '{}' nao origina nenhum REQ (direto ou via UC)", doc.front_matter.status().como_str()),
                    Some("Crie um REQ com 'origem' apontando para esta UH, ou para uma UC derivada dela.".into()),
                ))
            }
        })
        .collect()
}

// ── R8: UC tem >=1 historias ──────────────────────────────────────────

fn r8_uc_tem_historias(docs: &[Documento]) -> Vec<Diagnostico> {
    docs.iter()
        .filter_map(|doc| match &doc.front_matter {
            FrontMatter::Uc(uc) if uc.historias.is_empty() => Some(erro(
                "R8",
                doc,
                doc.linha_de("historias"),
                "UC sem nenhuma 'historias' declarada".into(),
                Some("Todo caso de uso precisa referenciar ao menos uma UH (§5.2.6).".into()),
            )),
            _ => None,
        })
        .collect()
}

// ── R9: artefato ativo referenciando artefato inativo (aviso) ────────

fn r9_ativo_referencia_inativo(
    docs: &[Documento],
    indice: &HashMap<&str, &Documento>,
) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        if !doc.front_matter.status().ativo() {
            continue;
        }
        for (campo, ids) in doc.front_matter.relacoes_saida() {
            let linha = doc.linha_de(campo);
            for id_ref in ids {
                if let Some(alvo) = indice.get(id_ref)
                    && !alvo.front_matter.status().ativo()
                {
                    diagnosticos.push(aviso(
                        "R9",
                        doc,
                        linha,
                        format!(
                            "campo '{campo}' referencia '{id_ref}', que esta {} (artefato inativo)",
                            alvo.front_matter.status().como_str()
                        ),
                        None,
                    ));
                }
            }
        }
    }
    diagnosticos
}

// ── R10: restringe/categoria em RF (erro/aviso); campo desconhecido (aviso) ──

fn r10_restringe_categoria_campo_desconhecido(docs: &[Documento]) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        if let FrontMatter::Req(req) = &doc.front_matter
            && matches!(req.tipo, TipoReq::Funcional)
        {
            if !req.restringe.is_empty() {
                diagnosticos.push(erro(
                    "R10",
                    doc,
                    doc.linha_de("restringe"),
                    "RF nao pode ter 'restringe' (exclusivo de RNF)".into(),
                    Some("Remova 'restringe' ou mude 'tipo' para nao_funcional.".into()),
                ));
            }
            if req.categoria.is_some() {
                diagnosticos.push(aviso(
                    "R10",
                    doc,
                    doc.linha_de("categoria"),
                    "RF com 'categoria' preenchida (exclusiva de RNF)".into(),
                    None,
                ));
            }
        }

        for (chave, linha) in &doc.chaves_desconhecidas {
            diagnosticos.push(aviso(
                "R10",
                doc,
                *linha,
                format!(
                    "campo '{chave}' nao e reconhecido para o tipo {:?}",
                    doc.tipo()
                ),
                Some("Remova o campo ou verifique se ha um erro de digitacao.".into()),
            ));
        }
    }
    diagnosticos
}

// ── R11: ciclo em deriva_de/depende_de/substitui ─────────────────────

fn r11_ciclos(docs: &[Documento]) -> Vec<Diagnostico> {
    let indice_relacoes = IndiceRelacoes::construir(docs);
    let Some(ciclo) = encontrar_ciclo(
        &indice_relacoes,
        docs,
        &["deriva_de", "depende_de", "substitui"],
    ) else {
        return Vec::new();
    };
    let Some(primeiro_id) = ciclo.first() else {
        return Vec::new();
    };
    let Some(doc) = docs.iter().find(|d| d.id() == *primeiro_id) else {
        return Vec::new();
    };
    vec![erro(
        "R11",
        doc,
        None,
        format!("ciclo detectado: {}", ciclo.join(" -> ")),
        Some("Quebre o ciclo removendo ou invertendo uma das referencias.".into()),
    )]
}

// ── R12: secoes obrigatorias do corpo; AC sem bloco gherkin completo ──

struct SecoesEsperadas {
    pt: &'static [&'static str],
    en: &'static [&'static str],
}

fn secoes_esperadas(tipo: TipoArtefato) -> SecoesEsperadas {
    match tipo {
        TipoArtefato::Uh => SecoesEsperadas {
            pt: &["**Como**", "**Quero**", "**Para**", "## Contexto"],
            en: &["**As a**", "**I want**", "**So that**", "## Context"],
        },
        TipoArtefato::Uc => SecoesEsperadas {
            pt: &[
                "## Pre-condicoes",
                "## Gatilho",
                "## Fluxo principal",
                "## Pos-condicoes",
            ],
            en: &[
                "## Preconditions",
                "## Trigger",
                "## Main flow",
                "## Postconditions",
            ],
        },
        TipoArtefato::Req => SecoesEsperadas {
            pt: &["## Enunciado", "## Justificativa"],
            en: &["## Statement", "## Rationale"],
        },
        TipoArtefato::Ac => SecoesEsperadas {
            pt: &["## Cenario"],
            en: &["## Scenario"],
        },
        TipoArtefato::Adr => SecoesEsperadas {
            pt: &["## Contexto e Declaracao do Problema", "## Decisao"],
            en: &["## Context and Problem Statement", "## Decision"],
        },
    }
}

fn tem_gherkin_completo(corpo: &str) -> bool {
    let pt = corpo.contains("Dado")
        && corpo.contains("Quando")
        && (corpo.contains("Entao") || corpo.contains("Então"));
    let en = corpo.contains("Given") && corpo.contains("When") && corpo.contains("Then");
    pt || en
}

fn r12_secoes_obrigatorias(docs: &[Documento]) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        let esperadas = secoes_esperadas(doc.tipo());
        let faltando_pt: Vec<&str> = esperadas
            .pt
            .iter()
            .filter(|m| !doc.corpo.contains(*m))
            .copied()
            .collect();
        let faltando_en: Vec<&str> = esperadas
            .en
            .iter()
            .filter(|m| !doc.corpo.contains(*m))
            .copied()
            .collect();
        if !faltando_pt.is_empty() && !faltando_en.is_empty() {
            let (idioma, faltando) = if faltando_pt.len() <= faltando_en.len() {
                ("pt-br", &faltando_pt)
            } else {
                ("en-us", &faltando_en)
            };
            diagnosticos.push(erro(
                "R12",
                doc,
                None,
                format!(
                    "faltam secoes/marcadores obrigatorios ({idioma}): {}",
                    faltando.join(", ")
                ),
                Some("Veja docs/_templates/ para a estrutura esperada deste tipo.".into()),
            ));
        }

        if doc.tipo() == TipoArtefato::Ac && !tem_gherkin_completo(&doc.corpo) {
            diagnosticos.push(erro(
                "R12",
                doc,
                None,
                "bloco de cenario sem as tres palavras-chave (Dado/Quando/Entao ou Given/When/Then)".into(),
                Some("Inclua um bloco ```gherkin``` com as tres palavras-chave do idioma do projeto.".into()),
            ));
        }
    }
    diagnosticos
}

// ── R13: REQ verificado com AC que o verifica nao todos verificados ──

fn r13_req_verificado_com_ac_nao_verificado(docs: &[Documento]) -> Vec<Diagnostico> {
    let mut acs_por_req: HashMap<&str, Vec<&Documento>> = HashMap::new();
    for doc in docs {
        if let FrontMatter::Ac(ac) = &doc.front_matter {
            for req_id in &ac.verifica {
                acs_por_req.entry(req_id.as_str()).or_default().push(doc);
            }
        }
    }

    docs.iter()
        .filter_map(|doc| {
            if !matches!(doc.front_matter, FrontMatter::Req(_))
                || doc.front_matter.status() != Status::Verificado
            {
                return None;
            }
            let acs = acs_por_req.get(doc.id())?;
            let todos_verificados = acs
                .iter()
                .all(|ac| ac.front_matter.status() == Status::Verificado);
            if todos_verificados {
                None
            } else {
                Some(aviso(
                    "R13",
                    doc,
                    None,
                    "REQ 'verificado' mas nem todos os AC que o verificam estao 'verificado'"
                        .into(),
                    None,
                ))
            }
        })
        .collect()
}

// ── R14: status de um artefato a frente do status de algo de que depende ──

fn rank_status(status: Status) -> Option<u8> {
    match status {
        Status::Rascunho => Some(0),
        Status::Proposto => Some(1),
        Status::Aprovado => Some(2),
        Status::Implementado => Some(3),
        Status::Verificado => Some(4),
        Status::Rejeitado | Status::Obsoleto => None,
    }
}

fn r14_status_adiantado(
    docs: &[Documento],
    indice: &HashMap<&str, &Documento>,
) -> Vec<Diagnostico> {
    let mut diagnosticos = Vec::new();
    for doc in docs {
        let Some(rank_doc) = rank_status(doc.front_matter.status()) else {
            continue;
        };
        for (campo, ids) in doc.front_matter.relacoes_saida() {
            let linha = doc.linha_de(campo);
            for id_ref in ids {
                if let Some(alvo) = indice.get(id_ref)
                    && let Some(rank_alvo) = rank_status(alvo.front_matter.status())
                    && rank_doc > rank_alvo
                {
                    diagnosticos.push(aviso(
                        "R14",
                        doc,
                        linha,
                        format!(
                            "status '{}' esta a frente do status '{}' de '{id_ref}' (via '{campo}')",
                            doc.front_matter.status().como_str(),
                            alvo.front_matter.status().como_str()
                        ),
                        None,
                    ));
                }
            }
        }
    }
    diagnosticos
}

#[cfg(test)]
mod testes_integracao {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    /// Grava `arquivos` (caminho relativo a `docs/` -> conteudo) em um
    /// diretorio temporario e carrega + valida o resultado.
    fn validar_fixture(arquivos: &[(&str, &str)]) -> Vec<Diagnostico> {
        let dir = tempfile::tempdir().unwrap();
        for (caminho, conteudo) in arquivos {
            let caminho_completo = dir.path().join(caminho);
            fs::create_dir_all(caminho_completo.parent().unwrap()).unwrap();
            fs::write(&caminho_completo, conteudo).unwrap();
        }
        let docs: Vec<Documento> = carregar_diretorio(dir.path())
            .into_iter()
            .map(|r| r.unwrap_or_else(|e| panic!("fixture nao deveria falhar ao carregar: {e}")))
            .collect();
        validar(&docs, &ConfiguracaoValidacao::default())
    }

    fn tem_regra(diagnosticos: &[Diagnostico], regra: &str) -> bool {
        diagnosticos.iter().any(|d| d.regra == regra)
    }

    const UH_0001: &str = "\
---
id: UH-0001
titulo: Recuperar acesso apos esquecer a senha
status: aprovado
versao: 1
responsavel: Fulano
---

# UH-0001 — Recuperar acesso apos esquecer a senha

**Como** usuario cadastrado
**Quero** redefinir minha senha
**Para** recuperar o acesso a conta

## Contexto
Usuarios esquecem a senha e precisam de um caminho de autoatendimento.
";

    const UC_0001: &str = "\
---
id: UC-0001
titulo: Redefinir senha por e-mail
status: aprovado
versao: 1
responsavel: Fulano
atores:
  primario: Usuario
historias: [UH-0001]
---

# UC-0001 — Redefinir senha por e-mail

## Pre-condicoes
Usuario possui e-mail cadastrado.

## Gatilho
Usuario solicita redefinicao de senha.

## Fluxo principal
1. Usuario informa o e-mail.
2. Sistema envia link de redefinicao.

## Pos-condicoes
Usuario recebe o link.
";

    const REQ_0001: &str = "\
---
id: REQ-0001
titulo: Enviar link de redefinicao
status: aprovado
versao: 1
responsavel: Fulano
tipo: funcional
origem: [UH-0001, UC-0001]
---

# REQ-0001 — Enviar link de redefinicao

## Enunciado
O sistema deve enviar um link de redefinicao de senha ao e-mail cadastrado.

## Justificativa
Permite que o usuario recupere o acesso sem suporte humano.
";

    const REQ_0003_RNF: &str = "\
---
id: REQ-0003
titulo: Link de uso unico
status: aprovado
versao: 1
responsavel: Fulano
tipo: nao_funcional
categoria: seguranca
escopo: local
origem: [UC-0001]
restringe: [REQ-0001]
metrica:
  alvo: expira em 30 minutos
---

# REQ-0003 — Link de uso unico

## Enunciado
O link de redefinicao deve expirar em 30 minutos apos o envio.

## Justificativa
Reduz a janela de exposicao a links vazados.
";

    const AC_0001: &str = "\
---
id: AC-0001
titulo: Link enviado com sucesso
status: aprovado
versao: 1
responsavel: Fulano
verifica: [REQ-0001]
contexto: UC-0001
---

# AC-0001 — Link enviado com sucesso

## Cenario
```gherkin
Dado que o usuario informou um e-mail cadastrado
Quando ele solicita a redefinicao de senha
Entao o sistema envia um link de redefinicao
```
";

    const AC_0003: &str = "\
---
id: AC-0003
titulo: Link expira apos 30 minutos
status: aprovado
versao: 1
responsavel: Fulano
verifica: [REQ-0003]
---

# AC-0003 — Link expira apos 30 minutos

## Cenario
```gherkin
Dado um link de redefinicao com mais de 30 minutos
Quando o usuario tenta usa-lo
Entao o sistema recusa o link
```
";

    fn conjunto_valido() -> Vec<(&'static str, &'static str)> {
        vec![
            ("uh/UH-0001.md", UH_0001),
            ("uc/UC-0001.md", UC_0001),
            ("reqs/REQ-0001.md", REQ_0001),
            ("reqs/REQ-0003.md", REQ_0003_RNF),
            ("ac/AC-0001.md", AC_0001),
            ("ac/AC-0003.md", AC_0003),
        ]
    }

    #[test]
    fn conjunto_minimo_valido_nao_gera_diagnosticos() {
        let diagnosticos = validar_fixture(&conjunto_valido());
        assert!(
            diagnosticos.is_empty(),
            "esperava zero diagnosticos, obteve: {diagnosticos:#?}"
        );
    }

    #[test]
    fn ca02_id_do_front_matter_difere_do_arquivo() {
        let mut arquivos = conjunto_valido();
        let req_com_id_trocado = REQ_0001.replace("id: REQ-0001", "id: REQ-0008");
        arquivos[2] = (
            "reqs/REQ-0001.md",
            Box::leak(req_com_id_trocado.into_boxed_str()),
        );
        let diagnosticos = validar_fixture(&arquivos);
        assert!(tem_regra(&diagnosticos, "R1"));
    }

    #[test]
    fn ca03_dois_arquivos_com_mesmo_id() {
        let mut arquivos = conjunto_valido();
        arquivos.push(("reqs/REQ-0001-duplicado.md", REQ_0001));
        let diagnosticos = validar_fixture(&arquivos);
        let duplicatas: Vec<_> = diagnosticos
            .iter()
            .filter(|d| d.regra == "R1" && d.mensagem.contains("duplicado"))
            .collect();
        assert_eq!(
            duplicatas.len(),
            2,
            "as duas ocorrencias devem ser reportadas"
        );
    }

    #[test]
    fn ca04_ac_referencia_req_inexistente_e_req_fica_sem_cobertura() {
        let mut arquivos = conjunto_valido();
        let ac_quebrado = AC_0001.replace("verifica: [REQ-0001]", "verifica: [REQ-0099]");
        arquivos[4] = ("ac/AC-0001.md", Box::leak(ac_quebrado.into_boxed_str()));
        let diagnosticos = validar_fixture(&arquivos);
        assert!(
            tem_regra(&diagnosticos, "R2"),
            "referencia inexistente deveria disparar R2"
        );
        assert!(
            tem_regra(&diagnosticos, "R4"),
            "REQ-0001 ficou sem AC ativo, deveria disparar R4"
        );
    }

    #[test]
    fn ca05_rnf_sem_metrica_alvo() {
        let mut arquivos = conjunto_valido();
        let rnf_sem_alvo = REQ_0003_RNF.replace("  alvo: expira em 30 minutos\n", "");
        arquivos[3] = ("reqs/REQ-0003.md", Box::leak(rnf_sem_alvo.into_boxed_str()));
        let diagnosticos = validar_fixture(&arquivos);
        assert!(tem_regra(&diagnosticos, "R5"));
    }

    #[test]
    fn rnf_local_sem_restringe_dispara_r6() {
        let mut arquivos = conjunto_valido();
        let rnf_sem_restringe = REQ_0003_RNF.replace("restringe: [REQ-0001]\n", "");
        arquivos[3] = (
            "reqs/REQ-0003.md",
            Box::leak(rnf_sem_restringe.into_boxed_str()),
        );
        let diagnosticos = validar_fixture(&arquivos);
        assert!(tem_regra(&diagnosticos, "R6"));
    }

    #[test]
    fn ca06_uh_aprovado_sem_req_e_uc_sem_historias() {
        let uh_orfao = UH_0001.replace("id: UH-0001", "id: UH-0002");
        let uc_sem_historias = UC_0001
            .replace("id: UC-0001", "id: UC-0002")
            .replace("historias: [UH-0001]", "historias: []");
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0002.md", Box::leak(uh_orfao.into_boxed_str())),
            (
                "uc/UC-0002.md",
                Box::leak(uc_sem_historias.into_boxed_str()),
            ),
        ]);
        assert!(tem_regra(&diagnosticos, "R7"));
        assert!(tem_regra(&diagnosticos, "R8"));
    }

    #[test]
    fn id_fora_do_formato_dispara_r1() {
        let uh_invalido = UH_0001.replace("id: UH-0001", "id: UH-1");
        let diagnosticos =
            validar_fixture(&[("uh/UH-0001.md", Box::leak(uh_invalido.into_boxed_str()))]);
        assert!(tem_regra(&diagnosticos, "R1"));
    }

    #[test]
    fn referencia_tipo_nao_permitido_dispara_r2() {
        // `historias` so aceita UH; apontar para um REQ deve falhar.
        let uc_com_historia_invalida =
            UC_0001.replace("historias: [UH-0001]", "historias: [REQ-0001]");
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", UH_0001),
            (
                "uc/UC-0001.md",
                Box::leak(uc_com_historia_invalida.into_boxed_str()),
            ),
            ("reqs/REQ-0001.md", REQ_0001),
        ]);
        assert!(tem_regra(&diagnosticos, "R2"));
    }

    #[test]
    fn r9_artefato_ativo_referenciando_inativo() {
        let uh_rejeitado = UH_0001.replace("status: aprovado", "status: rejeitado");
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", Box::leak(uh_rejeitado.into_boxed_str())),
            ("uc/UC-0001.md", UC_0001),
        ]);
        assert!(tem_regra(&diagnosticos, "R9"));
    }

    #[test]
    fn r10_rf_com_restringe_e_categoria() {
        let rf_invalido = REQ_0001.replace(
            "origem: [UH-0001, UC-0001]",
            "origem: [UH-0001, UC-0001]\nrestringe: [REQ-0003]\ncategoria: seguranca",
        );
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", UH_0001),
            ("uc/UC-0001.md", UC_0001),
            ("reqs/REQ-0001.md", Box::leak(rf_invalido.into_boxed_str())),
            ("reqs/REQ-0003.md", REQ_0003_RNF),
            ("ac/AC-0001.md", AC_0001),
            ("ac/AC-0003.md", AC_0003),
        ]);
        let erros_r10: Vec<_> = diagnosticos
            .iter()
            .filter(|d| d.regra == "R10" && d.nivel == Nivel::Erro)
            .collect();
        let avisos_r10: Vec<_> = diagnosticos
            .iter()
            .filter(|d| d.regra == "R10" && d.nivel == Nivel::Aviso)
            .collect();
        assert_eq!(erros_r10.len(), 1, "RF com restringe deveria dar erro");
        assert!(!avisos_r10.is_empty(), "RF com categoria deveria dar aviso");
    }

    #[test]
    fn r10_campo_desconhecido_vira_aviso() {
        let uh_com_campo_extra =
            UH_0001.replace("responsavel: Fulano", "responsavel: Fulano\ncampo_x: 1");
        let diagnosticos = validar_fixture(&[(
            "uh/UH-0001.md",
            Box::leak(uh_com_campo_extra.into_boxed_str()),
        )]);
        assert!(diagnosticos.iter().any(|d| d.regra == "R10"
            && d.nivel == Nivel::Aviso
            && d.mensagem.contains("campo_x")));
    }

    #[test]
    fn r11_detecta_ciclo_em_deriva_de() {
        let req_a = REQ_0001.replace(
            "origem: [UH-0001, UC-0001]",
            "origem: [UH-0001]\nderiva_de: [REQ-0002]",
        );
        let req_b = REQ_0001.replace("id: REQ-0001", "id: REQ-0002").replace(
            "origem: [UH-0001, UC-0001]",
            "origem: [UH-0001]\nderiva_de: [REQ-0001]",
        );
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", UH_0001),
            ("reqs/REQ-0001.md", Box::leak(req_a.into_boxed_str())),
            ("reqs/REQ-0002.md", Box::leak(req_b.into_boxed_str())),
        ]);
        assert!(tem_regra(&diagnosticos, "R11"));
    }

    #[test]
    fn r12_uh_sem_secao_contexto_da_erro() {
        let uh_sem_contexto = UH_0001.replace("## Contexto\n", "").replace(
            "Usuarios esquecem a senha e precisam de um caminho de autoatendimento.\n",
            "",
        );
        let diagnosticos =
            validar_fixture(&[("uh/UH-0001.md", Box::leak(uh_sem_contexto.into_boxed_str()))]);
        assert!(tem_regra(&diagnosticos, "R12"));
    }

    #[test]
    fn r12_ac_sem_gherkin_completo_da_erro() {
        let ac_sem_entao = AC_0001.replace("Entao o sistema envia um link de redefinicao\n", "");
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", UH_0001),
            ("uc/UC-0001.md", UC_0001),
            ("reqs/REQ-0001.md", REQ_0001),
            ("ac/AC-0001.md", Box::leak(ac_sem_entao.into_boxed_str())),
        ]);
        assert!(tem_regra(&diagnosticos, "R12"));
    }

    #[test]
    fn r13_req_verificado_com_ac_nao_verificado() {
        let req_verificado = REQ_0001.replace("status: aprovado", "status: verificado");
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", UH_0001),
            ("uc/UC-0001.md", UC_0001),
            (
                "reqs/REQ-0001.md",
                Box::leak(req_verificado.into_boxed_str()),
            ),
            ("ac/AC-0001.md", AC_0001),
        ]);
        assert!(tem_regra(&diagnosticos, "R13"));
    }

    #[test]
    fn r14_status_adiantado_em_relacao_a_origem() {
        let uh_rascunho = UH_0001.replace("status: aprovado", "status: rascunho");
        let uc_implementado = UC_0001.replace("status: aprovado", "status: implementado");
        let diagnosticos = validar_fixture(&[
            ("uh/UH-0001.md", Box::leak(uh_rascunho.into_boxed_str())),
            ("uc/UC-0001.md", Box::leak(uc_implementado.into_boxed_str())),
        ]);
        assert!(tem_regra(&diagnosticos, "R14"));
    }
}
