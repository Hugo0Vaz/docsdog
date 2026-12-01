//! Calculo de proximo ID livre, geracao de slug, e montagem dos dados de
//! `init`/`new` (T-08, T-09, T-10, T-11, T-13).
//!
//! Este modulo so monta dados (`ArquivoGerado`/`NovoArtefato`); quem decide
//! se/como gravar em disco e a camada de CLI (T-02b: nucleo puro).

use std::path::{Path, PathBuf};

use regex::Regex;
use std::sync::OnceLock;
use walkdir::WalkDir;

use crate::i18n::{self, Idioma};
use crate::modelo::{Documento, TipoArtefato, relacao_por_campo};
use crate::validar::construir_indice;

fn regex_arquivo(prefixo: &str) -> Regex {
    Regex::new(&format!(r"^{prefixo}-(\d{{4}})(-.*)?\.md$")).unwrap()
}

/// Maior numero ja usado por `tipo` em `raiz_docs/<pasta>/`, considerando
/// tambem artefatos inativos (P-04: um ID nunca e reutilizado). Retorna 0 se
/// nao houver nenhum.
pub fn maior_numero_usado(raiz_docs: &Path, tipo: TipoArtefato) -> u32 {
    let pasta = raiz_docs.join(tipo.pasta());
    if !pasta.is_dir() {
        return 0;
    }
    let padrao = regex_arquivo(tipo.prefixo());
    let mut maior = 0u32;
    for entrada in WalkDir::new(&pasta)
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_map(Result::ok)
    {
        let nome = entrada.file_name().to_string_lossy().into_owned();
        if let Some(c) = padrao.captures(&nome)
            && let Ok(n) = c[1].parse::<u32>()
        {
            maior = maior.max(n);
        }
    }
    maior
}

/// Proximo ID livre para `tipo` (ex.: `US-0007`).
pub fn proximo_id(raiz_docs: &Path, tipo: TipoArtefato) -> String {
    let numero = maior_numero_usado(raiz_docs, tipo) + 1;
    format!("{}-{:04}", tipo.prefixo(), numero)
}

/// Gera um slug a partir do titulo: minusculo, sem acentos, `-` no lugar de
/// espacos/pontuacao, no maximo 50 caracteres (T-10).
pub fn slug(titulo: &str) -> String {
    static NAO_ALFANUMERICO: OnceLock<Regex> = OnceLock::new();
    let regex = NAO_ALFANUMERICO.get_or_init(|| Regex::new(r"[^a-z0-9]+").unwrap());

    let sem_acento = deunicode::deunicode(titulo).to_lowercase();
    let com_hifens = regex.replace_all(&sem_acento, "-");
    let aparado = com_hifens.trim_matches('-');
    aparado
        .chars()
        .take(50)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string()
}

// ── `init` (T-08, T-09) ────────────────────────────────────────────────

/// Um arquivo a ser criado por `init`, caminho relativo a `docs/`.
#[derive(Debug, Clone)]
pub struct ArquivoGerado {
    pub caminho_relativo: PathBuf,
    pub conteudo: String,
}

fn decisoes_iniciais(idioma: Idioma) -> &'static str {
    match idioma {
        Idioma::PtBr => {
            "# Decisoes\n\nDecisoes tomadas durante a adocao do padrao de documentacao, quando a\nespecificacao era ambigua ou permitia mais de uma escolha razoavel.\n"
        }
        Idioma::EnUs => {
            "# Decisions\n\nDecisions made while adopting the documentation standard, whenever the\nspecification was ambiguous or allowed more than one reasonable choice.\n"
        }
    }
}

/// Monta os arquivos que `init` deve gravar sob a raiz de `docs/`: o padrao
/// (`README.md`), `DECISOES.md`, os templates canonicos em `_templates/`, e,
/// se `com_exemplo`, o exemplo de referencia completo (§7).
pub fn arquivos_init(idioma: Idioma, com_exemplo: bool) -> Vec<ArquivoGerado> {
    let mut arquivos = vec![
        ArquivoGerado {
            caminho_relativo: PathBuf::from("README.md"),
            conteudo: i18n::readme_padrao(idioma).to_string(),
        },
        ArquivoGerado {
            caminho_relativo: PathBuf::from("DECISOES.md"),
            conteudo: decisoes_iniciais(idioma).to_string(),
        },
    ];

    for tipo in TipoArtefato::TODOS {
        arquivos.push(ArquivoGerado {
            caminho_relativo: PathBuf::from("_templates").join(format!("{}.md", tipo.prefixo())),
            conteudo: i18n::template(idioma, tipo).to_string(),
        });
    }

    if com_exemplo {
        for (relativo, conteudo) in i18n::arquivos_exemplo(idioma) {
            arquivos.push(ArquivoGerado {
                caminho_relativo: PathBuf::from(relativo),
                conteudo: conteudo.to_string(),
            });
        }
    }

    arquivos
}

// ── `new` (T-10, T-11) ───────────────────────────────────────────────────

/// Campos informados via flags de `docsdog new` que preenchem relacoes ou a
/// categoria de RNF. Campos vazios/`None` sao omitidos do front matter
/// gerado (ficam para o autor preencher).
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
pub struct OpcoesNovo {
    pub origem: Vec<String>,
    pub historias: Vec<String>,
    pub restringe: Vec<String>,
    pub deriva_de: Vec<String>,
    pub depende_de: Vec<String>,
    pub conflita_com: Vec<String>,
    pub verifica: Vec<String>,
    pub contexto: Option<String>,
    pub decisoes: Vec<String>,
    pub substitui: Vec<String>,
    /// `--nf <categoria>`: marca `tipo: nao_funcional` com esta categoria.
    pub nf_categoria: Option<String>,
}

impl OpcoesNovo {
    /// Relacoes de saida que esta instancia declara, no mesmo formato que
    /// `FrontMatter::relacoes_saida` usa para validacao (T-11: referencias
    /// invalidas abortam a criacao do arquivo, sem grava-lo).
    fn relacoes_saida(&self) -> Vec<(&'static str, &[String])> {
        vec![
            ("origem", &self.origem),
            ("historias", &self.historias),
            ("restringe", &self.restringe),
            ("deriva_de", &self.deriva_de),
            ("depende_de", &self.depende_de),
            ("conflita_com", &self.conflita_com),
            ("verifica", &self.verifica),
            ("decisoes", &self.decisoes),
            ("substitui", &self.substitui),
        ]
    }
}

/// Verifica que toda referencia informada via `opcoes` existe no conjunto
/// `docs` ja carregado e e de um tipo permitido para o campo. Retorna uma
/// mensagem por problema encontrado (vazio = tudo certo).
pub fn validar_referencias_novo(docs: &[Documento], opcoes: &OpcoesNovo) -> Vec<String> {
    let indice = construir_indice(docs);
    let mut problemas = Vec::new();

    for (campo, ids) in opcoes.relacoes_saida() {
        let Some(def) = relacao_por_campo(campo) else {
            continue;
        };
        for id in ids {
            match indice.get(id.as_str()) {
                None => problemas.push(format!("'{campo}' referencia '{id}', que nao existe")),
                Some(doc) if !def.destinos.contains(&doc.tipo()) => problemas.push(format!(
                    "'{campo}' referencia '{id}', do tipo {:?}, que nao e permitido nesse campo",
                    doc.tipo()
                )),
                Some(_) => {}
            }
        }
    }

    if let Some(contexto) = &opcoes.contexto
        && let Some(def) = relacao_por_campo("contexto")
    {
        match indice.get(contexto.as_str()) {
            None => problemas.push(format!(
                "'contexto' referencia '{contexto}', que nao existe"
            )),
            Some(doc) if !def.destinos.contains(&doc.tipo()) => problemas.push(format!(
                "'contexto' referencia '{contexto}', do tipo {:?}, que nao e permitido nesse campo",
                doc.tipo()
            )),
            Some(_) => {}
        }
    }

    problemas
}

fn formatar_lista(ids: &[String]) -> String {
    format!("[{}]", ids.join(", "))
}

/// Monta o front matter (YAML puro, sem comentarios) para um novo artefato.
fn montar_front_matter(
    tipo: TipoArtefato,
    id: &str,
    titulo: &str,
    responsavel: &str,
    opcoes: &OpcoesNovo,
) -> String {
    let mut linhas = vec![
        format!("id: {id}"),
        format!("titulo: \"{titulo}\""),
        "status: rascunho".to_string(),
        "versao: 1".to_string(),
        format!("responsavel: \"{responsavel}\""),
    ];

    match tipo {
        TipoArtefato::Us => {
            if !opcoes.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", formatar_lista(&opcoes.decisoes)));
            }
        }
        TipoArtefato::Uc => {
            linhas.push("atores:".to_string());
            linhas.push("  primario: \"{ator principal}\"".to_string());
            linhas.push(format!("historias: {}", formatar_lista(&opcoes.historias)));
            if !opcoes.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", formatar_lista(&opcoes.decisoes)));
            }
        }
        TipoArtefato::Req => {
            let nao_funcional = opcoes.nf_categoria.is_some();
            linhas.push(format!(
                "tipo: {}",
                if nao_funcional {
                    "nao_funcional"
                } else {
                    "funcional"
                }
            ));
            if let Some(categoria) = &opcoes.nf_categoria {
                linhas.push(format!("categoria: {categoria}"));
                linhas.push("escopo: local".to_string());
            }
            linhas.push(format!("origem: {}", formatar_lista(&opcoes.origem)));
            if !opcoes.deriva_de.is_empty() {
                linhas.push(format!("deriva_de: {}", formatar_lista(&opcoes.deriva_de)));
            }
            if !opcoes.restringe.is_empty() {
                linhas.push(format!("restringe: {}", formatar_lista(&opcoes.restringe)));
            }
            if !opcoes.depende_de.is_empty() {
                linhas.push(format!(
                    "depende_de: {}",
                    formatar_lista(&opcoes.depende_de)
                ));
            }
            if !opcoes.conflita_com.is_empty() {
                linhas.push(format!(
                    "conflita_com: {}",
                    formatar_lista(&opcoes.conflita_com)
                ));
            }
            if nao_funcional {
                linhas.push("metrica:".to_string());
                linhas.push("  alvo: \"{alvo mensuravel}\"".to_string());
            }
            if !opcoes.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", formatar_lista(&opcoes.decisoes)));
            }
        }
        TipoArtefato::Ac => {
            linhas.push(format!("verifica: {}", formatar_lista(&opcoes.verifica)));
            if let Some(contexto) = &opcoes.contexto {
                linhas.push(format!("contexto: {contexto}"));
            }
            linhas.push("automatizado: false".to_string());
            if !opcoes.decisoes.is_empty() {
                linhas.push(format!("decisoes: {}", formatar_lista(&opcoes.decisoes)));
            }
        }
        TipoArtefato::Adr => {
            if !opcoes.substitui.is_empty() {
                linhas.push(format!("substitui: {}", formatar_lista(&opcoes.substitui)));
            }
        }
    }

    format!("---\n{}\n---\n", linhas.join("\n"))
}

/// Um novo artefato pronto para ser gravado: caminho relativo a `docs/` e
/// conteudo completo do arquivo.
#[derive(Debug, Clone)]
pub struct NovoArtefato {
    pub caminho_relativo: PathBuf,
    pub conteudo: String,
}

/// Monta um novo artefato do tipo `tipo`, com o proximo ID livre em
/// `raiz_docs`. Nao valida referencias — chame `validar_referencias_novo`
/// antes, com os documentos ja carregados, e aborte sem gravar se houver
/// problemas (T-11).
pub fn novo_artefato(
    raiz_docs: &Path,
    idioma: Idioma,
    tipo: TipoArtefato,
    titulo: &str,
    responsavel: &str,
    opcoes: &OpcoesNovo,
) -> NovoArtefato {
    let id = proximo_id(raiz_docs, tipo);
    let slug_titulo = slug(titulo);
    let nome_arquivo = if slug_titulo.is_empty() {
        format!("{id}.md")
    } else {
        format!("{id}-{slug_titulo}.md")
    };

    let front_matter = montar_front_matter(tipo, &id, titulo, responsavel, opcoes);
    let corpo_preenchido = i18n::corpo_template(idioma, tipo)
        .replace("{{id}}", &id)
        .replace("{{titulo}}", titulo);

    NovoArtefato {
        caminho_relativo: PathBuf::from(tipo.pasta()).join(nome_arquivo),
        conteudo: format!("{front_matter}\n{corpo_preenchido}"),
    }
}

/// Como `novo_artefato`, mas a partir de um front matter completo (JSON vindo
/// de um formulario). `id` e `versao` sao sempre definidos aqui (proximo ID
/// livre, versao 1); o resto vem de `campos`. Como em `novo_artefato`, as
/// referencias nao sao validadas — use `validar_referencias_novo` antes.
pub fn novo_artefato_de_front_matter(
    raiz_docs: &Path,
    idioma: Idioma,
    tipo: TipoArtefato,
    mut campos: serde_json::Value,
) -> Result<NovoArtefato, crate::editar::ErroEdicao> {
    let id = proximo_id(raiz_docs, tipo);
    if let Some(obj) = campos.as_object_mut() {
        obj.insert("id".into(), id.clone().into());
        obj.insert("versao".into(), 1.into());
    }
    let front_matter = crate::editar::front_matter_de_json(tipo, campos)?;
    let titulo = front_matter.titulo().to_string();
    let corpo = i18n::corpo_template(idioma, tipo)
        .replace("{{id}}", &id)
        .replace("{{titulo}}", &titulo);
    let doc = crate::modelo::Documento {
        caminho: PathBuf::new(),
        front_matter,
        corpo,
        linha_por_chave: Default::default(),
        chaves_desconhecidas: Vec::new(),
    };
    let slug_titulo = slug(&titulo);
    let nome = if slug_titulo.is_empty() {
        format!("{id}.md")
    } else {
        format!("{id}-{slug_titulo}.md")
    };
    Ok(NovoArtefato {
        caminho_relativo: PathBuf::from(tipo.pasta()).join(nome),
        conteudo: crate::fmt::normalizar(&doc),
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    #[test]
    fn proximo_id_comeca_em_1_quando_pasta_nao_existe() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(proximo_id(dir.path(), TipoArtefato::Us), "US-0001");
    }

    #[test]
    fn proximo_id_considera_arquivos_inativos_e_com_slug() {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path().join("us");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("US-0001-login.md"), "").unwrap();
        fs::write(pasta.join("US-0003-obsoleta.md"), "").unwrap();
        assert_eq!(proximo_id(dir.path(), TipoArtefato::Us), "US-0004");
    }

    #[test]
    fn slug_remove_acentos_e_pontuacao() {
        assert_eq!(
            slug("Redefinir Senha: Opção Rápida!"),
            "redefinir-senha-opcao-rapida"
        );
    }

    #[test]
    fn slug_trunca_em_50_caracteres() {
        let titulo = "a".repeat(80);
        assert_eq!(slug(&titulo).len(), 50);
    }

    #[test]
    fn arquivos_init_sem_exemplo_tem_readme_decisoes_e_5_templates() {
        let arquivos = arquivos_init(Idioma::PtBr, false);
        assert_eq!(arquivos.len(), 2 + 5);
        assert!(
            arquivos
                .iter()
                .any(|a| a.caminho_relativo == Path::new("README.md"))
        );
        assert!(
            arquivos
                .iter()
                .any(|a| a.caminho_relativo == Path::new("_templates/US.md"))
        );
    }

    #[test]
    fn arquivos_init_com_exemplo_soma_13_artefatos() {
        let arquivos = arquivos_init(Idioma::PtBr, true);
        assert_eq!(arquivos.len(), 2 + 5 + 13);
    }

    #[test]
    fn novo_artefato_us_carrega_e_valida_sem_erros_de_referencia() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("us")).unwrap();

        let opcoes = OpcoesNovo::default();
        let novo = novo_artefato(
            dir.path(),
            Idioma::PtBr,
            TipoArtefato::Us,
            "Recuperar acesso",
            "Fulano",
            &opcoes,
        );
        assert_eq!(
            novo.caminho_relativo,
            PathBuf::from("us/US-0001-recuperar-acesso.md")
        );

        let caminho_absoluto = dir.path().join(&novo.caminho_relativo);
        fs::write(&caminho_absoluto, &novo.conteudo).unwrap();

        let doc = crate::carregar::carregar_diretorio(dir.path())
            .into_iter()
            .next()
            .unwrap()
            .expect("artefato gerado por novo_artefato deveria carregar sem erro");
        assert_eq!(doc.id(), "US-0001");
        assert_eq!(doc.front_matter.titulo(), "Recuperar acesso");
    }

    #[test]
    fn validar_referencias_novo_detecta_id_inexistente() {
        let opcoes = OpcoesNovo {
            origem: vec!["US-9999".into()],
            ..Default::default()
        };
        let problemas = validar_referencias_novo(&[], &opcoes);
        assert_eq!(problemas.len(), 1);
        assert!(problemas[0].contains("US-9999"));
    }

    #[test]
    fn validar_referencias_novo_detecta_conflita_com_inexistente() {
        let opcoes = OpcoesNovo {
            conflita_com: vec!["REQ-9999".into()],
            ..Default::default()
        };
        let problemas = validar_referencias_novo(&[], &opcoes);
        assert_eq!(problemas.len(), 1);
        assert!(problemas[0].contains("REQ-9999"));
    }

    #[test]
    fn montar_front_matter_inclui_depende_de_e_conflita_com() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("reqs")).unwrap();

        let opcoes = OpcoesNovo {
            origem: vec!["US-0001".into()],
            depende_de: vec!["REQ-0001".into()],
            conflita_com: vec!["REQ-0002".into()],
            ..Default::default()
        };
        let novo = novo_artefato(
            dir.path(),
            Idioma::PtBr,
            TipoArtefato::Req,
            "Tempo de login",
            "Fulano",
            &opcoes,
        );
        assert!(novo.conteudo.contains("depende_de: [REQ-0001]"));
        assert!(novo.conteudo.contains("conflita_com: [REQ-0002]"));
    }
}
