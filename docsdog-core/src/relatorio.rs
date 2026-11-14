//! Geracao de `TRACE.md`, `impacto`, `grafo` e `mostrar` como `String` — esta
//! camada nunca grava em disco nem imprime (T-02b); quem chama decide.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use crate::modelo::{CATEGORIAS_RNF_NATIVAS, Documento, FrontMatter, Nivel, TipoArtefato};
use crate::rastrear::IndiceRelacoes;
use crate::validar::{ConfiguracaoValidacao, validar};

fn indice_por_id(docs: &[Documento]) -> HashMap<&str, &Documento> {
    docs.iter().map(|d| (d.id(), d)).collect()
}

fn caminho_relativo(doc: &Documento, raiz_docs: &Path) -> String {
    doc.caminho
        .strip_prefix(raiz_docs)
        .unwrap_or(&doc.caminho)
        .to_string_lossy()
        .replace('\\', "/")
}

fn link(id: &str, docs_por_id: &HashMap<&str, &Documento>, raiz_docs: &Path) -> String {
    match docs_por_id.get(id) {
        Some(doc) => format!("[{id}]({})", caminho_relativo(doc, raiz_docs)),
        None => id.to_string(),
    }
}

fn lista_ou_traco(
    ids: &[&str],
    docs_por_id: &HashMap<&str, &Documento>,
    raiz_docs: &Path,
) -> String {
    if ids.is_empty() {
        "-".to_string()
    } else {
        ids.iter()
            .map(|id| link(id, docs_por_id, raiz_docs))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn ids_ordenados<'a>(arestas: &[crate::rastrear::Aresta<'a>], campo: &str) -> Vec<&'a str> {
    let mut ids: Vec<&str> = arestas
        .iter()
        .filter(|a| a.campo == campo)
        .map(|a| a.alvo)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

// ── TRACE.md (T-17, T-18) ─────────────────────────────────────────────

pub fn trace_markdown(
    docs: &[Documento],
    raiz_docs: &Path,
    config: &ConfiguracaoValidacao,
) -> String {
    let mut docs_ordenados: Vec<&Documento> = docs.iter().collect();
    docs_ordenados.sort_by(|a, b| a.id().cmp(b.id()));
    let docs_por_id = indice_por_id(docs);
    let indice = IndiceRelacoes::construir(docs);

    let mut saida = String::new();
    saida.push_str("# TRACE\n\n");
    saida.push_str("> Gerado por `docsdog trace`. Nao edite a mao.\n\n");

    saida.push_str(&secao_cadeia(
        &docs_ordenados,
        &docs_por_id,
        &indice,
        raiz_docs,
    ));
    saida.push_str(&secao_requisitos(
        &docs_ordenados,
        &docs_por_id,
        &indice,
        raiz_docs,
    ));
    saida.push_str(&secao_rnf_por_categoria(&docs_ordenados, config));
    saida.push_str(&secao_cobertura(&docs_ordenados));
    saida.push_str(&secao_orfaos(docs, config));

    saida
}

fn secao_cadeia<'a>(
    docs: &[&'a Documento],
    docs_por_id: &HashMap<&str, &'a Documento>,
    indice: &IndiceRelacoes<'a>,
    raiz_docs: &Path,
) -> String {
    let mut linhas = vec![
        "## Cadeia US -> UC -> REQ -> AC\n".to_string(),
        "| US | UC | REQ | AC |".to_string(),
        "|----|----|-----|----|".to_string(),
    ];

    for doc in docs {
        if doc.tipo() != TipoArtefato::Us {
            continue;
        }
        let us = link(doc.id(), docs_por_id, raiz_docs);
        let ucs = ids_ordenados(indice.entrada(doc.id()), "detalhada_por");
        let reqs_diretos = ids_ordenados(indice.entrada(doc.id()), "origina");

        let mut alguma_linha = false;
        for uc in &ucs {
            let uc_link = link(uc, docs_por_id, raiz_docs);
            let reqs_da_uc = ids_ordenados(indice.entrada(uc), "origina");
            if reqs_da_uc.is_empty() {
                linhas.push(format!("| {us} | {uc_link} | - | - |"));
                alguma_linha = true;
                continue;
            }
            for req in &reqs_da_uc {
                let req_link = link(req, docs_por_id, raiz_docs);
                let acs = ids_ordenados(indice.entrada(req), "verificado_por");
                if acs.is_empty() {
                    linhas.push(format!("| {us} | {uc_link} | {req_link} | - |"));
                } else {
                    for ac in &acs {
                        linhas.push(format!(
                            "| {us} | {uc_link} | {req_link} | {} |",
                            link(ac, docs_por_id, raiz_docs)
                        ));
                    }
                }
                alguma_linha = true;
            }
        }
        for req in &reqs_diretos {
            let req_link = link(req, docs_por_id, raiz_docs);
            let acs = ids_ordenados(indice.entrada(req), "verificado_por");
            if acs.is_empty() {
                linhas.push(format!("| {us} | - | {req_link} | - |"));
            } else {
                for ac in &acs {
                    linhas.push(format!(
                        "| {us} | - | {req_link} | {} |",
                        link(ac, docs_por_id, raiz_docs)
                    ));
                }
            }
            alguma_linha = true;
        }
        if !alguma_linha {
            linhas.push(format!("| {us} | - | - | - |"));
        }
    }

    linhas.push(String::new());
    linhas.join("\n") + "\n"
}

fn secao_requisitos<'a>(
    docs: &[&'a Documento],
    docs_por_id: &HashMap<&str, &'a Documento>,
    indice: &IndiceRelacoes<'a>,
    raiz_docs: &Path,
) -> String {
    let mut linhas = vec![
        "## Requisitos\n".to_string(),
        "| ID | Titulo | Tipo | Categoria | Status | Origem | Restringe | Restringido por | Verificado por | Metodo |".to_string(),
        "|----|--------|------|-----------|--------|--------|-----------|-----------------|-----------------|--------|".to_string(),
    ];

    for doc in docs {
        let FrontMatter::Req(req) = &doc.front_matter else {
            continue;
        };
        let origem = ids_ordenados(indice.saida(doc.id()), "origem");
        let restringe = ids_ordenados(indice.saida(doc.id()), "restringe");
        let restringido_por = ids_ordenados(indice.entrada(doc.id()), "restringido_por");
        let verificado_por = ids_ordenados(indice.entrada(doc.id()), "verificado_por");
        let tipo = if matches!(req.tipo, crate::modelo::TipoReq::Funcional) {
            "funcional"
        } else {
            "nao_funcional"
        };
        let categoria = req.categoria.as_deref().unwrap_or("-");
        let metodo = req.verificacao.map(|v| v.como_str()).unwrap_or("-");

        linhas.push(format!(
            "| {} | {} | {tipo} | {categoria} | {} | {} | {} | {} | {} | {metodo} |",
            link(doc.id(), docs_por_id, raiz_docs),
            doc.front_matter.titulo(),
            doc.front_matter.status().como_str(),
            lista_ou_traco(&origem, docs_por_id, raiz_docs),
            lista_ou_traco(&restringe, docs_por_id, raiz_docs),
            lista_ou_traco(&restringido_por, docs_por_id, raiz_docs),
            lista_ou_traco(&verificado_por, docs_por_id, raiz_docs),
        ));
    }

    linhas.push(String::new());
    linhas.join("\n") + "\n"
}

fn secao_rnf_por_categoria(docs: &[&Documento], config: &ConfiguracaoValidacao) -> String {
    let mut por_categoria: BTreeMap<&str, Vec<&Documento>> = BTreeMap::new();
    for doc in docs {
        if let FrontMatter::Req(req) = &doc.front_matter
            && matches!(req.tipo, crate::modelo::TipoReq::NaoFuncional)
            && let Some(categoria) = &req.categoria
        {
            por_categoria
                .entry(categoria.as_str())
                .or_default()
                .push(doc);
        }
    }

    let mut linhas = vec!["## RNF por categoria\n".to_string()];
    for (categoria, reqs) in &por_categoria {
        linhas.push(format!(
            "- **{categoria}**: {}",
            reqs.iter().map(|d| d.id()).collect::<Vec<_>>().join(", ")
        ));
    }

    let mut sem_requisitos: Vec<&str> = CATEGORIAS_RNF_NATIVAS
        .iter()
        .chain(
            config
                .categorias_extras
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .iter(),
        )
        .copied()
        .filter(|c| !por_categoria.contains_key(c))
        .collect();
    sem_requisitos.sort_unstable();
    sem_requisitos.dedup();
    if !sem_requisitos.is_empty() {
        linhas.push(format!(
            "\nCategorias sem requisitos: {}",
            sem_requisitos.join(", ")
        ));
    }

    linhas.push(String::new());
    linhas.join("\n") + "\n"
}

fn secao_cobertura(docs: &[&Documento]) -> String {
    let reqs: Vec<&&Documento> = docs
        .iter()
        .filter(|d| matches!(d.front_matter, FrontMatter::Req(_)))
        .collect();
    let acs: Vec<&&Documento> = docs
        .iter()
        .filter(|d| matches!(d.front_matter, FrontMatter::Ac(_)))
        .collect();

    let mut verificadores_ativos: HashMap<&str, usize> = HashMap::new();
    for doc in &acs {
        if let FrontMatter::Ac(ac) = &doc.front_matter
            && doc.front_matter.status().ativo()
        {
            for req_id in &ac.verifica {
                *verificadores_ativos.entry(req_id.as_str()).or_insert(0) += 1;
            }
        }
    }

    let reqs_ativos: Vec<&&&Documento> = reqs
        .iter()
        .filter(|d| d.front_matter.status().ativo())
        .collect();
    let reqs_cobertos = reqs_ativos
        .iter()
        .filter(|d| verificadores_ativos.get(d.id()).copied().unwrap_or(0) > 0)
        .count();
    let pct_cobertura = percentual(reqs_cobertos, reqs_ativos.len());

    let acs_automatizados = acs
        .iter()
        .filter(|d| matches!(&d.front_matter, FrontMatter::Ac(ac) if ac.automatizado))
        .count();
    let pct_automatizados = percentual(acs_automatizados, acs.len());

    let mut por_status: BTreeMap<&str, usize> = BTreeMap::new();
    for doc in &reqs {
        *por_status
            .entry(doc.front_matter.status().como_str())
            .or_insert(0) += 1;
    }

    let mut linhas = vec![
        "## Cobertura\n".to_string(),
        format!(
            "- REQ ativos verificados por AC ativo: {reqs_cobertos}/{} ({pct_cobertura}%)",
            reqs_ativos.len()
        ),
        format!(
            "- AC automatizados: {acs_automatizados}/{} ({pct_automatizados}%)",
            acs.len()
        ),
        "- REQ por status:".to_string(),
    ];
    for (status, quantidade) in &por_status {
        linhas.push(format!(
            "  - {status}: {quantidade} ({}%)",
            percentual(*quantidade, reqs.len())
        ));
    }

    linhas.push(String::new());
    linhas.join("\n") + "\n"
}

fn percentual(parte: usize, total: usize) -> u32 {
    if total == 0 {
        0
    } else {
        ((parte as f64 / total as f64) * 100.0).round() as u32
    }
}

fn secao_orfaos(docs: &[Documento], config: &ConfiguracaoValidacao) -> String {
    let orfaos: Vec<_> = validar(docs, config)
        .into_iter()
        .filter(|d| d.nivel == Nivel::Erro && matches!(d.regra, "R3" | "R4" | "R7" | "R8"))
        .collect();

    let mut linhas = vec!["## Orfaos\n".to_string()];
    if orfaos.is_empty() {
        linhas.push("Nenhum.\n".to_string());
    } else {
        for d in &orfaos {
            linhas.push(format!(
                "- `{}` ({}): {}",
                crate::modelo::caminho_exibivel(&d.arquivo),
                d.regra,
                d.mensagem
            ));
        }
        linhas.push(String::new());
    }
    linhas.join("\n")
}

// ── impacto (T-20, T-21) ─────────────────────────────────────────────

pub fn impacto_texto(id: &str, docs: &[Documento], montante: bool) -> String {
    let indice = IndiceRelacoes::construir(docs);
    let docs_por_id = indice_por_id(docs);
    let fecho = if montante {
        indice.fecho_montante(id)
    } else {
        indice.fecho_jusante(id)
    };

    let mut por_tipo: BTreeMap<&'static str, Vec<&str>> = BTreeMap::new();
    for id_alcancado in fecho {
        if let Some(doc) = docs_por_id.get(id_alcancado) {
            por_tipo
                .entry(doc.tipo().prefixo())
                .or_default()
                .push(id_alcancado);
        }
    }
    for lista in por_tipo.values_mut() {
        lista.sort_unstable();
    }

    let direcao = if montante { "a montante" } else { "a jusante" };
    let mut linhas = vec![format!("Impacto {direcao} de {id}:\n")];
    if por_tipo.is_empty() {
        linhas.push("Nenhum artefato alcancado.".to_string());
    }
    for (tipo, ids) in &por_tipo {
        linhas.push(format!("{tipo}:"));
        for id_item in ids {
            let extra = docs_por_id
                .get(id_item)
                .and_then(|d| match &d.front_matter {
                    FrontMatter::Ac(ac) => ac.teste_ref.as_deref(),
                    _ => None,
                })
                .map(|t| format!("  (teste_ref: {t})"))
                .unwrap_or_default();
            let titulo = docs_por_id
                .get(id_item)
                .map(|d| d.front_matter.titulo())
                .unwrap_or("");
            linhas.push(format!("  - {id_item} — {titulo}{extra}"));
        }
    }
    linhas.join("\n")
}

// ── grafo (T-22) ──────────────────────────────────────────────────────

pub fn grafo_mermaid(docs: &[Documento], foco: Option<&str>) -> String {
    let indice = IndiceRelacoes::construir(docs);
    let docs_por_id = indice_por_id(docs);

    let ids_incluidos: Vec<&str> = match foco {
        None => {
            let mut todos: Vec<&str> = docs.iter().map(|d| d.id()).collect();
            todos.sort_unstable();
            todos
        }
        Some(id) => {
            let mut conjunto: Vec<&str> = indice
                .fecho_montante(id)
                .into_iter()
                .chain(indice.fecho_jusante(id))
                .chain(std::iter::once(id))
                .collect();
            conjunto.sort_unstable();
            conjunto.dedup();
            conjunto
        }
    };
    let incluido = |id: &str| ids_incluidos.contains(&id);

    let mut linhas = vec!["flowchart LR".to_string()];
    for id in &ids_incluidos {
        let Some(doc) = docs_por_id.get(id) else {
            continue;
        };
        let estilo = if doc.front_matter.status().ativo() {
            ""
        } else {
            ":::inativo"
        };
        linhas.push(format!(
            "    {id}[\"{id}: {}\"]{estilo}",
            doc.front_matter.titulo()
        ));
    }
    linhas.push("    classDef inativo stroke-dasharray: 5 5".to_string());

    let mut arestas_vistas = std::collections::HashSet::new();
    for id in &ids_incluidos {
        for aresta in indice.saida(id) {
            if !incluido(aresta.alvo) {
                continue;
            }
            let chave = (*id, aresta.campo, aresta.alvo);
            if arestas_vistas.insert(chave) {
                linhas.push(format!("    {id} -->|{}| {}", aresta.campo, aresta.alvo));
            }
        }
    }

    linhas.join("\n") + "\n"
}

// ── mostrar (T-26) ────────────────────────────────────────────────────

pub fn mostrar_texto(id: &str, docs: &[Documento]) -> Option<String> {
    let docs_por_id = indice_por_id(docs);
    let doc = *docs_por_id.get(id)?;
    let indice = IndiceRelacoes::construir(docs);

    let mut linhas = vec![
        format!("{} — {}", doc.id(), doc.front_matter.titulo()),
        format!("tipo: {:?}", doc.tipo()),
        format!("status: {}", doc.front_matter.status().como_str()),
        format!("versao: {}", doc.front_matter.versao()),
        format!("arquivo: {}", crate::modelo::caminho_exibivel(&doc.caminho)),
        String::new(),
        "relacoes diretas:".to_string(),
    ];
    let saida = doc.front_matter.relacoes_saida();
    if saida.iter().all(|(_, ids)| ids.is_empty()) {
        linhas.push("  (nenhuma)".to_string());
    }
    for (campo, ids) in &saida {
        if !ids.is_empty() {
            linhas.push(format!("  {campo}: {}", ids.join(", ")));
        }
    }

    linhas.push(String::new());
    linhas.push("relacoes inversas:".to_string());
    let entrada = indice.entrada(id);
    if entrada.is_empty() {
        linhas.push("  (nenhuma)".to_string());
    } else {
        let mut por_campo: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for aresta in entrada {
            por_campo.entry(aresta.campo).or_default().push(aresta.alvo);
        }
        for (campo, mut ids) in por_campo {
            ids.sort_unstable();
            linhas.push(format!("  {campo}: {}", ids.join(", ")));
        }
    }

    Some(linhas.join("\n"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    const US: &str = "---\nid: US-0001\ntitulo: Recuperar acesso\nstatus: aprovado\nversao: 1\nresponsavel: F\n---\ncorpo\n";
    const UC: &str = "---\nid: UC-0001\ntitulo: Redefinir senha\nstatus: aprovado\nversao: 1\nresponsavel: F\natores:\n  primario: U\nhistorias: [US-0001]\n---\ncorpo\n";
    const REQ: &str = "---\nid: REQ-0001\ntitulo: Enviar link\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [UC-0001]\n---\ncorpo\n";
    const AC: &str = "---\nid: AC-0001\ntitulo: Link enviado\nstatus: aprovado\nversao: 1\nresponsavel: F\nverifica: [REQ-0001]\nautomatizado: true\n---\n## Cenario\n```gherkin\nDado\nQuando\nEntao\n```\n";

    fn carregar_fixture() -> (tempfile::TempDir, Vec<Documento>) {
        let dir = tempfile::tempdir().unwrap();
        for (caminho, conteudo) in [
            ("us/US-0001.md", US),
            ("uc/UC-0001.md", UC),
            ("reqs/REQ-0001.md", REQ),
            ("ac/AC-0001.md", AC),
        ] {
            let caminho_completo = dir.path().join(caminho);
            fs::create_dir_all(caminho_completo.parent().unwrap()).unwrap();
            fs::write(&caminho_completo, conteudo).unwrap();
        }
        let docs = carregar_diretorio(dir.path())
            .into_iter()
            .map(Result::unwrap)
            .collect();
        (dir, docs)
    }

    #[test]
    fn trace_e_deterministico() {
        let (dir, docs) = carregar_fixture();
        let config = ConfiguracaoValidacao::default();
        let primeiro = trace_markdown(&docs, dir.path(), &config);
        let segundo = trace_markdown(&docs, dir.path(), &config);
        assert_eq!(primeiro, segundo);
        assert!(primeiro.contains("US-0001"));
        assert!(primeiro.contains("REQ-0001"));
        assert!(primeiro.contains("AC-0001"));
    }

    #[test]
    fn trace_cobertura_mostra_100_por_cento() {
        let (dir, docs) = carregar_fixture();
        let config = ConfiguracaoValidacao::default();
        let texto = trace_markdown(&docs, dir.path(), &config);
        assert!(texto.contains("REQ ativos verificados por AC ativo: 1/1 (100%)"));
        assert!(texto.contains("AC automatizados: 1/1 (100%)"));
    }

    #[test]
    fn impacto_jusante_de_us_inclui_uc_req_e_ac() {
        let (_dir, docs) = carregar_fixture();
        let texto = impacto_texto("US-0001", &docs, false);
        assert!(texto.contains("UC-0001"));
        assert!(texto.contains("REQ-0001"));
        assert!(texto.contains("AC-0001"));
    }

    #[test]
    fn grafo_com_foco_restringe_ao_subgrafo() {
        let (_dir, docs) = carregar_fixture();
        let mermaid = grafo_mermaid(&docs, Some("REQ-0001"));
        assert!(mermaid.starts_with("flowchart LR"));
        assert!(mermaid.contains("REQ-0001"));
        assert!(mermaid.contains("UC-0001"));
    }

    #[test]
    fn mostrar_inclui_relacoes_diretas_e_inversas() {
        let (_dir, docs) = carregar_fixture();
        let texto = mostrar_texto("UC-0001", &docs).unwrap();
        assert!(texto.contains("historias: US-0001"));
        assert!(texto.contains("origina: REQ-0001"));
    }

    #[test]
    fn mostrar_retorna_none_para_id_inexistente() {
        let (_dir, docs) = carregar_fixture();
        assert!(mostrar_texto("US-9999", &docs).is_none());
    }
}
