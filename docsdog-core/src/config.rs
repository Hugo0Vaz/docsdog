//! `docs/.spec.yaml` — configuracao opcional do projeto (T-24): categorias
//! RNF extras, termos vagos extras para o lint, regras ignoradas por ID, e o
//! idioma padrao de `init`/`new` quando `--lang` nao e informado.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::i18n::Idioma;
use crate::lint::ConfiguracaoLint;
use crate::validar::ConfiguracaoValidacao;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Ignorar {
    pub id: String,
    pub regra: String,
}

/// Valores usados nos documentos que valem para o projeto inteiro. Quando um
/// artefato passa a usar um valor novo, ele tambem entra aqui (`registrar`).
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Registro {
    /// `responsavel`, `stakeholders`, `decisores`, `consultados`, `informados`, `atores`.
    pub pessoas: Vec<String>,
    /// `epico`.
    pub epicos: Vec<String>,
    /// `tags`.
    pub tags: Vec<String>,
}

impl Registro {
    fn campos(&mut self) -> [(&'static str, &mut Vec<String>); 3] {
        [
            ("pessoas", &mut self.pessoas),
            ("epicos", &mut self.epicos),
            ("tags", &mut self.tags),
        ]
    }

    /// Valores project-wide presentes no front matter (em JSON) de um artefato.
    pub fn do_front_matter(fm: &serde_json::Value) -> Registro {
        fn texto(v: Option<&serde_json::Value>, alvo: &mut Vec<String>) {
            match v {
                // "PREENCHER" e o marcador de responsavel nao informado, nao uma pessoa
                Some(serde_json::Value::String(t))
                    if !t.trim().is_empty() && t.trim() != "PREENCHER" =>
                {
                    alvo.push(t.trim().to_string())
                }
                Some(serde_json::Value::Array(xs)) => {
                    for x in xs {
                        texto(Some(x), alvo);
                    }
                }
                _ => {}
            }
        }
        let mut r = Registro::default();
        for campo in [
            "responsavel",
            "stakeholders",
            "decisores",
            "consultados",
            "informados",
        ] {
            texto(fm.get(campo), &mut r.pessoas);
        }
        texto(fm.pointer("/atores/primario"), &mut r.pessoas);
        texto(fm.pointer("/atores/secundarios"), &mut r.pessoas);
        texto(fm.get("epico"), &mut r.epicos);
        texto(fm.get("tags"), &mut r.tags);
        r
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    #[serde(flatten)]
    pub registro: Registro,
    pub categorias_extras: Vec<String>,
    pub termos_vagos_extras: Vec<String>,
    pub ignorar: Vec<Ignorar>,
    pub idioma: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            registro: Registro::default(),
            categorias_extras: Vec::new(),
            termos_vagos_extras: Vec::new(),
            ignorar: Vec::new(),
            idioma: Idioma::PADRAO.token().to_string(),
        }
    }
}

impl Config {
    /// Le `raiz_docs/.spec.yaml`; na ausencia do arquivo (ou em caso de erro
    /// de parse) retorna a configuracao padrao — `.spec.yaml` e opcional.
    pub fn carregar(raiz_docs: &Path) -> Config {
        let caminho = raiz_docs.join(".spec.yaml");
        match std::fs::read_to_string(&caminho) {
            Ok(texto) => serde_saphyr::from_str(&texto).unwrap_or_default(),
            Err(_) => Config::default(),
        }
    }

    /// Inclui em `raiz_docs/.spec.yaml` os valores project-wide (pessoas, epicos,
    /// tags) do front matter que ainda nao constam la. Cria o arquivo se preciso
    /// e preserva o restante do conteudo. Retorna se algo mudou.
    pub fn registrar(raiz_docs: &Path, front_matter: &serde_json::Value) -> std::io::Result<bool> {
        let caminho = raiz_docs.join(".spec.yaml");
        let texto = match std::fs::read_to_string(&caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let config_atual = if texto.trim().is_empty() {
            Config::default()
        } else {
            serde_saphyr::from_str::<Config>(&texto)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?
        };
        let mut registro = config_atual.registro.clone();
        let novos = Registro::do_front_matter(front_matter);
        let mut mudou = false;
        let mut novos = novos;
        for ((_, atual), (_, extra)) in registro.campos().into_iter().zip(novos.campos()) {
            for v in extra.drain(..) {
                if !atual.contains(&v) {
                    atual.push(v);
                    mudou = true;
                }
            }
        }
        if !mudou {
            return Ok(false);
        }
        let mut config = config_atual;
        config.registro = registro;
        config.salvar(raiz_docs)?;
        Ok(true)
    }

    /// Grava a configuracao em `raiz_docs/.spec.yaml`. Chaves desconhecidas e
    /// comentarios fora dos blocos das chaves conhecidas sao preservados; as
    /// chaves conhecidas sao regeneradas em estilo de bloco.
    pub fn salvar(&self, raiz_docs: &Path) -> std::io::Result<()> {
        const CHAVES: [&str; 7] = [
            "idioma:",
            "categorias_extras:",
            "termos_vagos_extras:",
            "ignorar:",
            "pessoas:",
            "epicos:",
            "tags:",
        ];
        let caminho = raiz_docs.join(".spec.yaml");
        let texto = match std::fs::read_to_string(&caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let mut saida = String::new();
        let mut pulando = false;
        for linha in texto.lines() {
            if CHAVES.iter().any(|k| linha.starts_with(k)) {
                pulando = true;
                continue;
            }
            if pulando
                && (linha.starts_with(' ')
                    || linha.starts_with('\t')
                    || linha.starts_with("- ")
                    || linha.trim().is_empty())
            {
                continue;
            }
            pulando = false;
            saida.push_str(linha);
            saida.push('\n');
        }
        // JSON e um subconjunto valido de escalar YAML entre aspas
        let q = |v: &str| serde_json::to_string(v).unwrap_or_default();
        let limpa = |xs: &[String]| {
            let mut vistos: Vec<String> = Vec::new();
            for x in xs.iter().map(|x| x.trim()).filter(|x| !x.is_empty()) {
                if !vistos.iter().any(|v| v == x) {
                    vistos.push(x.to_string());
                }
            }
            vistos
        };
        saida.push_str(&format!("idioma: {}\n", self.idioma().token()));
        let listas = [
            ("categorias_extras", &self.categorias_extras),
            ("termos_vagos_extras", &self.termos_vagos_extras),
            ("pessoas", &self.registro.pessoas),
            ("epicos", &self.registro.epicos),
            ("tags", &self.registro.tags),
        ];
        for (nome, valores) in listas {
            let valores = limpa(valores);
            if valores.is_empty() {
                continue;
            }
            saida.push_str(&format!("{nome}:\n"));
            for v in valores {
                saida.push_str(&format!("  - {}\n", q(&v)));
            }
        }
        let ignorar: Vec<&Ignorar> = self
            .ignorar
            .iter()
            .filter(|i| !i.id.trim().is_empty() && !i.regra.trim().is_empty())
            .collect();
        if !ignorar.is_empty() {
            saida.push_str("ignorar:\n");
            for i in ignorar {
                saida.push_str(&format!(
                    "  - id: {}\n    regra: {}\n",
                    q(i.id.trim()),
                    q(i.regra.trim())
                ));
            }
        }
        std::fs::write(&caminho, saida)
    }

    pub fn idioma(&self) -> Idioma {
        Idioma::de_token(&self.idioma).unwrap_or(Idioma::PADRAO)
    }

    pub fn para_validacao(&self) -> ConfiguracaoValidacao {
        ConfiguracaoValidacao {
            categorias_extras: self.categorias_extras.clone(),
            ignorar: self
                .ignorar
                .iter()
                .map(|i| (i.id.clone(), i.regra.clone()))
                .collect(),
        }
    }

    pub fn para_lint(&self) -> ConfiguracaoLint {
        ConfiguracaoLint {
            termos_vagos_extras: self.termos_vagos_extras.clone(),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    #[test]
    fn ausencia_do_arquivo_usa_padrao() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::carregar(dir.path());
        assert!(config.categorias_extras.is_empty());
        assert_eq!(config.idioma(), Idioma::PtBr);
    }

    #[test]
    fn registrar_inclui_valores_novos_e_preserva_o_resto() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(".spec.yaml"),
            "# config\nidioma: en-us\npessoas:\n  - \"Ana\"\ntermos_vagos_extras: [turbo]\n",
        )
        .unwrap();
        let fm = serde_json::json!({
            "responsavel": "Bruno", "stakeholders": ["Ana", "Caio"], "epico": "Login",
            "tags": ["auth"], "atores": {"primario": "Dev", "secundarios": []}
        });
        assert!(Config::registrar(dir.path(), &fm).unwrap());
        assert!(!Config::registrar(dir.path(), &fm).unwrap());
        let texto = fs::read_to_string(dir.path().join(".spec.yaml")).unwrap();
        assert!(texto.contains("# config") && texto.contains("termos_vagos_extras"));
        let c = Config::carregar(dir.path());
        assert_eq!(c.registro.pessoas, vec!["Ana", "Bruno", "Caio", "Dev"]);
        assert_eq!(c.registro.epicos, vec!["Login"]);
        assert_eq!(c.registro.tags, vec!["auth"]);
        assert_eq!(c.idioma(), Idioma::EnUs);
        assert_eq!(c.termos_vagos_extras, vec!["turbo"]);
    }

    #[test]
    fn salvar_regrava_chaves_conhecidas_e_preserva_as_demais() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(".spec.yaml"),
            "# topo\nfuturo: 1\nidioma: pt-br\ncategorias_extras: [velha]\nignorar:\n  - id: REQ-0001\n    regra: R5\n",
        )
        .unwrap();
        let mut c = Config::carregar(dir.path());
        c.idioma = "en-us".into();
        c.categorias_extras = vec!["acessibilidade".into(), " ".into(), "acessibilidade".into()];
        c.ignorar.clear();
        c.registro.tags = vec!["auth".into()];
        c.salvar(dir.path()).unwrap();
        let texto = fs::read_to_string(dir.path().join(".spec.yaml")).unwrap();
        assert!(texto.contains("# topo") && texto.contains("futuro: 1"));
        let r = Config::carregar(dir.path());
        assert_eq!(r.idioma(), Idioma::EnUs);
        assert_eq!(r.categorias_extras, vec!["acessibilidade"]);
        assert!(r.ignorar.is_empty());
        assert_eq!(r.registro.tags, vec!["auth"]);
    }

    #[test]
    fn registrar_cria_o_arquivo_quando_ausente() {
        let dir = tempfile::tempdir().unwrap();
        Config::registrar(dir.path(), &serde_json::json!({"responsavel": "Ana"})).unwrap();
        assert_eq!(Config::carregar(dir.path()).registro.pessoas, vec!["Ana"]);
    }

    #[test]
    fn carrega_categorias_extras_e_idioma() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(".spec.yaml"),
            "categorias_extras: [acessibilidade]\nidioma: en-us\nignorar:\n  - id: REQ-0001\n    regra: R5\n",
        )
        .unwrap();
        let config = Config::carregar(dir.path());
        assert_eq!(config.categorias_extras, vec!["acessibilidade"]);
        assert_eq!(config.idioma(), Idioma::EnUs);
        assert_eq!(config.ignorar.len(), 1);
        assert_eq!(config.ignorar[0].id, "REQ-0001");
    }
}
