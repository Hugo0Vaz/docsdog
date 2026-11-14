//! Idiomas suportados e os textos (templates, `docs/README.md`, exemplo de
//! referencia) embarcados no binario para cada um. Chaves de front matter e
//! valores de enum NAO mudam com o idioma — so a prosa (comentarios dos
//! templates, secoes, docs/README.md e o conteudo do exemplo).

use crate::modelo::TipoArtefato;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idioma {
    PtBr,
    EnUs,
}

impl Idioma {
    pub const TODOS: [Idioma; 2] = [Idioma::PtBr, Idioma::EnUs];
    pub const PADRAO: Idioma = Idioma::PtBr;

    pub fn token(self) -> &'static str {
        match self {
            Idioma::PtBr => "pt-br",
            Idioma::EnUs => "en-us",
        }
    }

    pub fn de_token(token: &str) -> Option<Idioma> {
        Idioma::TODOS.into_iter().find(|i| i.token() == token)
    }
}

/// Template canonico (com comentarios de orientacao) para `tipo`, no idioma
/// dado. Usado tanto para popular `docs/_templates/` quanto como base do
/// corpo gerado por `new`.
pub fn template(idioma: Idioma, tipo: TipoArtefato) -> &'static str {
    match (idioma, tipo) {
        (Idioma::PtBr, TipoArtefato::Us) => include_str!("assets/templates/pt-br/us.md"),
        (Idioma::PtBr, TipoArtefato::Uc) => include_str!("assets/templates/pt-br/uc.md"),
        (Idioma::PtBr, TipoArtefato::Req) => include_str!("assets/templates/pt-br/req.md"),
        (Idioma::PtBr, TipoArtefato::Ac) => include_str!("assets/templates/pt-br/ac.md"),
        (Idioma::PtBr, TipoArtefato::Adr) => include_str!("assets/templates/pt-br/adr.md"),
        (Idioma::EnUs, TipoArtefato::Us) => include_str!("assets/templates/en-us/us.md"),
        (Idioma::EnUs, TipoArtefato::Uc) => include_str!("assets/templates/en-us/uc.md"),
        (Idioma::EnUs, TipoArtefato::Req) => include_str!("assets/templates/en-us/req.md"),
        (Idioma::EnUs, TipoArtefato::Ac) => include_str!("assets/templates/en-us/ac.md"),
        (Idioma::EnUs, TipoArtefato::Adr) => include_str!("assets/templates/en-us/adr.md"),
    }
}

/// `docs/README.md` (o padrao), gerado por `init`.
pub fn readme_padrao(idioma: Idioma) -> &'static str {
    match idioma {
        Idioma::PtBr => include_str!("assets/readme/pt-br.md"),
        Idioma::EnUs => include_str!("assets/readme/en-us.md"),
    }
}

/// Corpo (apos o front matter) do template de `tipo`, para ser reaproveitado
/// pelos arquivos gerados por `new` — a parte de orientacao/estrutura nao
/// muda por instancia, so o front matter e gerado programaticamente.
pub fn corpo_template(idioma: Idioma, tipo: TipoArtefato) -> &'static str {
    let texto = template(idioma, tipo);
    // O template tem exatamente duas cercas `---`; o corpo comeca depois da
    // segunda.
    let mut partes = texto.splitn(3, "---\n");
    partes.next(); // antes da primeira cerca (vazio)
    partes.next(); // front matter
    partes.next().unwrap_or("").trim_start_matches(['\n', '\r'])
}

/// Arquivos do exemplo de referencia (§7) para `idioma`: caminho relativo a
/// `docs/` -> conteudo. Gerado por `init --exemplo`.
pub fn arquivos_exemplo(idioma: Idioma) -> &'static [(&'static str, &'static str)] {
    match idioma {
        Idioma::PtBr => &[
            (
                "us/US-0001-recuperar-acesso.md",
                include_str!("assets/exemplo/pt-br/us/US-0001-recuperar-acesso.md"),
            ),
            (
                "uc/UC-0001-redefinir-senha-por-email.md",
                include_str!("assets/exemplo/pt-br/uc/UC-0001-redefinir-senha-por-email.md"),
            ),
            (
                "reqs/REQ-0001-enviar-link-de-redefinicao.md",
                include_str!("assets/exemplo/pt-br/reqs/REQ-0001-enviar-link-de-redefinicao.md"),
            ),
            (
                "reqs/REQ-0002-definir-nova-senha.md",
                include_str!("assets/exemplo/pt-br/reqs/REQ-0002-definir-nova-senha.md"),
            ),
            (
                "reqs/REQ-0003-link-de-uso-unico.md",
                include_str!("assets/exemplo/pt-br/reqs/REQ-0003-link-de-uso-unico.md"),
            ),
            (
                "reqs/REQ-0004-desempenho-do-envio.md",
                include_str!("assets/exemplo/pt-br/reqs/REQ-0004-desempenho-do-envio.md"),
            ),
            (
                "reqs/REQ-0005-nao-revelar-cadastro.md",
                include_str!("assets/exemplo/pt-br/reqs/REQ-0005-nao-revelar-cadastro.md"),
            ),
            (
                "ac/AC-0001-link-enviado.md",
                include_str!("assets/exemplo/pt-br/ac/AC-0001-link-enviado.md"),
            ),
            (
                "ac/AC-0002-nova-senha-encerra-sessoes.md",
                include_str!("assets/exemplo/pt-br/ac/AC-0002-nova-senha-encerra-sessoes.md"),
            ),
            (
                "ac/AC-0003-link-expira.md",
                include_str!("assets/exemplo/pt-br/ac/AC-0003-link-expira.md"),
            ),
            (
                "ac/AC-0004-envio-dentro-do-prazo.md",
                include_str!("assets/exemplo/pt-br/ac/AC-0004-envio-dentro-do-prazo.md"),
            ),
            (
                "ac/AC-0005-resposta-identica.md",
                include_str!("assets/exemplo/pt-br/ac/AC-0005-resposta-identica.md"),
            ),
            (
                "adr/ADR-0001-token-assinado-de-uso-unico.md",
                include_str!("assets/exemplo/pt-br/adr/ADR-0001-token-assinado-de-uso-unico.md"),
            ),
        ],
        Idioma::EnUs => &[
            (
                "us/US-0001-recover-access.md",
                include_str!("assets/exemplo/en-us/us/US-0001-recover-access.md"),
            ),
            (
                "uc/UC-0001-reset-password-by-email.md",
                include_str!("assets/exemplo/en-us/uc/UC-0001-reset-password-by-email.md"),
            ),
            (
                "reqs/REQ-0001-send-reset-link.md",
                include_str!("assets/exemplo/en-us/reqs/REQ-0001-send-reset-link.md"),
            ),
            (
                "reqs/REQ-0002-set-new-password.md",
                include_str!("assets/exemplo/en-us/reqs/REQ-0002-set-new-password.md"),
            ),
            (
                "reqs/REQ-0003-single-use-link.md",
                include_str!("assets/exemplo/en-us/reqs/REQ-0003-single-use-link.md"),
            ),
            (
                "reqs/REQ-0004-send-performance.md",
                include_str!("assets/exemplo/en-us/reqs/REQ-0004-send-performance.md"),
            ),
            (
                "reqs/REQ-0005-no-account-enumeration.md",
                include_str!("assets/exemplo/en-us/reqs/REQ-0005-no-account-enumeration.md"),
            ),
            (
                "ac/AC-0001-link-sent.md",
                include_str!("assets/exemplo/en-us/ac/AC-0001-link-sent.md"),
            ),
            (
                "ac/AC-0002-new-password-ends-sessions.md",
                include_str!("assets/exemplo/en-us/ac/AC-0002-new-password-ends-sessions.md"),
            ),
            (
                "ac/AC-0003-link-expires.md",
                include_str!("assets/exemplo/en-us/ac/AC-0003-link-expires.md"),
            ),
            (
                "ac/AC-0004-delivery-within-budget.md",
                include_str!("assets/exemplo/en-us/ac/AC-0004-delivery-within-budget.md"),
            ),
            (
                "ac/AC-0005-identical-response.md",
                include_str!("assets/exemplo/en-us/ac/AC-0005-identical-response.md"),
            ),
            (
                "adr/ADR-0001-signed-single-use-token.md",
                include_str!("assets/exemplo/en-us/adr/ADR-0001-signed-single-use-token.md"),
            ),
        ],
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_tipo_tem_template_nos_dois_idiomas() {
        for idioma in Idioma::TODOS {
            for tipo in TipoArtefato::TODOS {
                assert!(!template(idioma, tipo).is_empty());
            }
        }
    }

    #[test]
    fn corpo_template_nao_contem_a_cerca_de_front_matter() {
        let corpo = corpo_template(Idioma::PtBr, TipoArtefato::Us);
        assert!(!corpo.starts_with("---"));
        assert!(corpo.starts_with('#'));
    }

    #[test]
    fn exemplo_tem_treze_artefatos_nos_dois_idiomas() {
        for idioma in Idioma::TODOS {
            assert_eq!(arquivos_exemplo(idioma).len(), 13);
        }
    }

    #[test]
    fn de_token_aceita_os_tokens_conhecidos() {
        assert_eq!(Idioma::de_token("pt-br"), Some(Idioma::PtBr));
        assert_eq!(Idioma::de_token("en-us"), Some(Idioma::EnUs));
        assert_eq!(Idioma::de_token("fr-fr"), None);
    }
}
