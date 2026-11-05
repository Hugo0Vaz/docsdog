//! `docs/.spec.yaml` — configuracao opcional do projeto (T-24): categorias
//! RNF extras, termos vagos extras para o lint, regras ignoradas por ID, e o
//! idioma padrao de `init`/`new` quando `--lang` nao e informado.

use std::path::Path;

use serde::Deserialize;

use crate::i18n::Idioma;
use crate::lint::ConfiguracaoLint;
use crate::validar::ConfiguracaoValidacao;

#[derive(Debug, Clone, Deserialize)]
pub struct Ignorar {
    pub id: String,
    pub regra: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    pub categorias_extras: Vec<String>,
    pub termos_vagos_extras: Vec<String>,
    pub ignorar: Vec<Ignorar>,
    pub idioma: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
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
