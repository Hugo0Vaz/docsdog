//! Edicao de artefatos existentes. Puro (T-02b): devolve o conteudo do
//! arquivo; quem grava em disco e o front-end (CLI/GUI).
//!
//! O front matter e sempre regravado em forma canonica (`fmt::normalizar`),
//! portanto comentarios YAML nao sao preservados; o corpo nunca e alterado.

use std::path::PathBuf;

use crate::carregar::construir_front_matter;
use crate::fmt::normalizar;
use crate::modelo::{Documento, FrontMatter, Status, TipoArtefato};

#[derive(Debug, thiserror::Error)]
pub enum ErroEdicao {
    #[error("front matter invalido para {tipo:?}: {mensagem}")]
    FrontMatterInvalido {
        tipo: TipoArtefato,
        mensagem: String,
    },
    #[error("o id de um artefato e imutavel ({atual} -> {novo})")]
    IdAlterado { atual: String, novo: String },
}

/// Converte o front matter vindo de uma UI (JSON, sem o campo `artefato`)
/// em um `FrontMatter` tipado do `tipo` dado.
pub fn front_matter_de_json(
    tipo: TipoArtefato,
    valor: serde_json::Value,
) -> Result<FrontMatter, ErroEdicao> {
    let mut valor = valor;
    if let Some(obj) = valor.as_object_mut() {
        obj.remove("artefato");
    }
    construir_front_matter(tipo, valor).map_err(|e| ErroEdicao::FrontMatterInvalido {
        tipo,
        mensagem: e.to_string(),
    })
}

/// Monta o conteudo completo do arquivo de `doc` com `front_matter` e `corpo`
/// novos. O ID e o tipo nao podem mudar. Se `incrementar_versao`, soma 1 a
/// `versao` (SPEC §10, passo 4).
pub fn aplicar_edicao(
    doc: &Documento,
    mut front_matter: FrontMatter,
    corpo: &str,
    incrementar_versao: bool,
) -> Result<String, ErroEdicao> {
    if front_matter.tipo() != doc.tipo() || front_matter.id() != doc.id() {
        return Err(ErroEdicao::IdAlterado {
            atual: doc.id().to_string(),
            novo: front_matter.id().to_string(),
        });
    }
    if incrementar_versao {
        definir_versao(&mut front_matter, doc.front_matter.versao() + 1);
    }
    let editado = Documento {
        caminho: PathBuf::from(&doc.caminho),
        front_matter,
        corpo: corpo.to_string(),
        linha_por_chave: Default::default(),
        chaves_desconhecidas: Vec::new(),
    };
    Ok(normalizar(&editado))
}

/// Atalho: marca o artefato como `obsoleto` (versao + 1) mantendo o corpo.
pub fn obsoletar(doc: &Documento) -> String {
    let mut fm = doc.front_matter.clone();
    definir_status(&mut fm, Status::Obsoleto);
    definir_versao(&mut fm, doc.front_matter.versao() + 1);
    let editado = Documento {
        front_matter: fm,
        ..doc.clone()
    };
    normalizar(&editado)
}

fn definir_versao(fm: &mut FrontMatter, v: u32) {
    match fm {
        FrontMatter::Us(f) => f.versao = v,
        FrontMatter::Uc(f) => f.versao = v,
        FrontMatter::Req(f) => f.versao = v,
        FrontMatter::Ac(f) => f.versao = v,
        FrontMatter::Adr(f) => f.versao = v,
    }
}

fn definir_status(fm: &mut FrontMatter, s: Status) {
    match fm {
        FrontMatter::Us(f) => f.status = s,
        FrontMatter::Uc(f) => f.status = s,
        FrontMatter::Req(f) => f.status = s,
        FrontMatter::Ac(f) => f.status = s,
        FrontMatter::Adr(f) => f.status = s,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    fn doc_us() -> (tempfile::TempDir, Documento) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("us")).unwrap();
        fs::write(
            dir.path().join("us/US-0001-x.md"),
            "---\nid: US-0001\ntitulo: X\nstatus: rascunho\nversao: 1\nresponsavel: F\n---\n\n# Corpo\n",
        )
        .unwrap();
        let doc = carregar_diretorio(dir.path()).remove(0).unwrap();
        (dir, doc)
    }

    #[test]
    fn edita_titulo_e_incrementa_versao() {
        let (_d, doc) = doc_us();
        let json = serde_json::json!({
            "artefato": "us", "id": "US-0001", "titulo": "Novo", "status": "aprovado",
            "versao": 1, "responsavel": "F"
        });
        let fm = front_matter_de_json(TipoArtefato::Us, json).unwrap();
        let out = aplicar_edicao(&doc, fm, "# Novo corpo\n", true).unwrap();
        assert!(out.contains("titulo: \"Novo\""));
        assert!(out.contains("status: aprovado"));
        assert!(out.contains("versao: 2"));
        assert!(out.ends_with("# Novo corpo\n"));
    }

    #[test]
    fn id_e_imutavel() {
        let (_d, doc) = doc_us();
        let json = serde_json::json!({
            "id": "US-0002", "titulo": "X", "status": "rascunho", "versao": 1, "responsavel": "F"
        });
        let fm = front_matter_de_json(TipoArtefato::Us, json).unwrap();
        assert!(matches!(
            aplicar_edicao(&doc, fm, "", false),
            Err(ErroEdicao::IdAlterado { .. })
        ));
    }

    #[test]
    fn json_invalido_e_rejeitado() {
        let json = serde_json::json!({ "id": "US-0001" });
        assert!(front_matter_de_json(TipoArtefato::Us, json).is_err());
    }

    #[test]
    fn obsoletar_muda_status_e_versao() {
        let (_d, doc) = doc_us();
        let out = obsoletar(&doc);
        assert!(out.contains("status: obsoleto"));
        assert!(out.contains("versao: 2"));
        assert!(out.ends_with("# Corpo\n"));
    }

    #[test]
    fn documento_serializa_para_json() {
        let (_d, doc) = doc_us();
        let v = serde_json::to_value(&doc).unwrap();
        assert_eq!(v["front_matter"]["artefato"], "us");
        assert_eq!(v["front_matter"]["id"], "US-0001");
    }
}
