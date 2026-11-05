//! Normalizacao do front matter (T-25): ordem canonica das chaves, listas em
//! formato flow (`[A, B]`), IDs ordenados dentro das listas. O corpo nunca e
//! alterado.

use crate::modelo::{Documento, FrontMatter};

fn yaml_str(valor: &str) -> String {
    format!("\"{}\"", valor.replace('\\', "\\\\").replace('"', "\\\""))
}

fn lista_flow(ids: &[String]) -> String {
    let mut ordenados: Vec<&str> = ids.iter().map(String::as_str).collect();
    ordenados.sort_unstable();
    format!("[{}]", ordenados.join(", "))
}

/// Recalcula o front matter de `doc` em ordem canonica a partir dos dados ja
/// tipados, e devolve o arquivo completo (front matter + corpo original).
pub fn normalizar(doc: &Documento) -> String {
    let mut linhas = vec![
        format!("id: {}", doc.front_matter.id()),
        format!("titulo: {}", yaml_str(doc.front_matter.titulo())),
        format!("status: {}", doc.front_matter.status().como_str()),
        format!("versao: {}", doc.front_matter.versao()),
    ];

    match &doc.front_matter {
        FrontMatter::Uh(f) => {
            linhas.push(format!("responsavel: {}", yaml_str(&f.responsavel)));
            if let Some(p) = f.prioridade {
                linhas.push(format!("prioridade: {}", p.como_str()));
            }
            if !f.tags.is_empty() {
                linhas.push(format!("tags: {}", lista_flow(&f.tags)));
            }
            if !f.stakeholders.is_empty() {
                linhas.push(format!("stakeholders: {}", lista_flow(&f.stakeholders)));
            }
            if let Some(epico) = &f.epico {
                linhas.push(format!("epico: {}", yaml_str(epico)));
            }
            if !f.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", lista_flow(&f.decisoes)));
            }
        }
        FrontMatter::Uc(f) => {
            linhas.push(format!("responsavel: {}", yaml_str(&f.responsavel)));
            if let Some(p) = f.prioridade {
                linhas.push(format!("prioridade: {}", p.como_str()));
            }
            if !f.tags.is_empty() {
                linhas.push(format!("tags: {}", lista_flow(&f.tags)));
            }
            linhas.push("atores:".to_string());
            linhas.push(format!("  primario: {}", yaml_str(&f.atores.primario)));
            if !f.atores.secundarios.is_empty() {
                linhas.push(format!(
                    "  secundarios: {}",
                    lista_flow(&f.atores.secundarios)
                ));
            }
            linhas.push(format!("historias: {}", lista_flow(&f.historias)));
            if !f.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", lista_flow(&f.decisoes)));
            }
        }
        FrontMatter::Req(f) => {
            linhas.push(format!("responsavel: {}", yaml_str(&f.responsavel)));
            if let Some(p) = f.prioridade {
                linhas.push(format!("prioridade: {}", p.como_str()));
            }
            if let Some(r) = f.risco {
                linhas.push(format!("risco: {}", r.como_str()));
            }
            if let Some(d) = f.dificuldade {
                linhas.push(format!("dificuldade: {}", d.como_str()));
            }
            if let Some(v) = f.verificacao {
                linhas.push(format!("verificacao: {}", v.como_str()));
            }
            if !f.tags.is_empty() {
                linhas.push(format!("tags: {}", lista_flow(&f.tags)));
            }
            linhas.push(format!("tipo: {}", f.tipo.como_str()));
            if let Some(categoria) = &f.categoria {
                linhas.push(format!("categoria: {categoria}"));
            }
            if let Some(subtipo) = &f.subtipo {
                linhas.push(format!("subtipo: {}", yaml_str(subtipo)));
            }
            if let Some(escopo) = f.escopo {
                linhas.push(format!("escopo: {}", escopo.como_str()));
            }
            linhas.push(format!("origem: {}", lista_flow(&f.origem)));
            if !f.deriva_de.is_empty() {
                linhas.push(format!("deriva_de: {}", lista_flow(&f.deriva_de)));
            }
            if !f.restringe.is_empty() {
                linhas.push(format!("restringe: {}", lista_flow(&f.restringe)));
            }
            if !f.depende_de.is_empty() {
                linhas.push(format!("depende_de: {}", lista_flow(&f.depende_de)));
            }
            if !f.conflita_com.is_empty() {
                linhas.push(format!("conflita_com: {}", lista_flow(&f.conflita_com)));
            }
            if let Some(metrica) = &f.metrica {
                linhas.push("metrica:".to_string());
                if let Some(medida) = &metrica.medida {
                    linhas.push(format!("  medida: {}", yaml_str(medida)));
                }
                linhas.push(format!("  alvo: {}", yaml_str(&metrica.alvo)));
                if let Some(condicao) = &metrica.condicao {
                    linhas.push(format!("  condicao: {}", yaml_str(condicao)));
                }
            }
            if !f.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", lista_flow(&f.decisoes)));
            }
        }
        FrontMatter::Ac(f) => {
            linhas.push(format!("responsavel: {}", yaml_str(&f.responsavel)));
            if let Some(v) = f.verificacao {
                linhas.push(format!("verificacao: {}", v.como_str()));
            }
            if !f.tags.is_empty() {
                linhas.push(format!("tags: {}", lista_flow(&f.tags)));
            }
            linhas.push(format!("verifica: {}", lista_flow(&f.verifica)));
            if let Some(contexto) = &f.contexto {
                linhas.push(format!("contexto: {contexto}"));
            }
            linhas.push(format!("automatizado: {}", f.automatizado));
            if let Some(teste_ref) = &f.teste_ref {
                linhas.push(format!("teste_ref: {}", yaml_str(teste_ref)));
            }
            if !f.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", lista_flow(&f.decisoes)));
            }
        }
        FrontMatter::Adr(f) => {
            linhas.push(format!("responsavel: {}", yaml_str(&f.responsavel)));
            if !f.tags.is_empty() {
                linhas.push(format!("tags: {}", lista_flow(&f.tags)));
            }
            if !f.substitui.is_empty() {
                linhas.push(format!("substitui: {}", lista_flow(&f.substitui)));
            }
            if let Some(data) = &f.data_decisao {
                linhas.push(format!("data_decisao: {}", yaml_str(data)));
            }
            if !f.decisores.is_empty() {
                linhas.push(format!("decisores: {}", lista_flow(&f.decisores)));
            }
            if !f.consultados.is_empty() {
                linhas.push(format!("consultados: {}", lista_flow(&f.consultados)));
            }
            if !f.informados.is_empty() {
                linhas.push(format!("informados: {}", lista_flow(&f.informados)));
            }
        }
    }

    format!("---\n{}\n---\n\n{}", linhas.join("\n"), doc.corpo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    fn carregar_um(conteudo: &str) -> (tempfile::TempDir, Documento) {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path().join("uh");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("UH-0001.md"), conteudo).unwrap();
        let doc = carregar_diretorio(dir.path())
            .into_iter()
            .next()
            .unwrap()
            .unwrap();
        (dir, doc)
    }

    #[test]
    fn normalizar_ordena_listas_e_preserva_corpo() {
        let conteudo = "---\nresponsavel: Fulano\ntags: [b, a]\nid: UH-0001\nstatus: aprovado\nversao: 1\ntitulo: X\n---\n\n# Corpo original\n\nNao mude isto.\n";
        let (_dir, doc) = carregar_um(conteudo);
        let normalizado = normalizar(&doc);
        assert!(normalizado.starts_with("---\nid: UH-0001\ntitulo: \"X\"\nstatus: aprovado\nversao: 1\nresponsavel: \"Fulano\"\ntags: [a, b]\n---\n"));
        assert!(normalizado.contains("# Corpo original\n\nNao mude isto.\n"));
    }

    #[test]
    fn normalizar_e_idempotente() {
        let conteudo = "---\nid: UH-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: Fulano\ntags: [a, b]\n---\n\ncorpo\n";
        let (dir, doc) = carregar_um(conteudo);
        let primeira = normalizar(&doc);

        let pasta = dir.path().join("uh");
        fs::write(pasta.join("UH-0001.md"), &primeira).unwrap();
        let doc2 = carregar_diretorio(dir.path())
            .into_iter()
            .next()
            .unwrap()
            .unwrap();
        let segunda = normalizar(&doc2);

        assert_eq!(primeira, segunda);
    }
}
