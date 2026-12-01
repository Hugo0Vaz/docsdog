//! Tipos de dominio do padrao de documentacao: enums, front matter por tipo de
//! artefato e a tabela de relacoes (fonte unica de verdade, usada por
//! `validar`, `rastrear` e `relatorio`).

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

// ── Tipo de artefato ────────────────────────────────────────────────

/// Os cinco tipos de artefato do padrao. US/UC/REQ/AC vem da SPEC
/// (ISO/IEC/IEEE 29148); ADR e uma extensao do DocsDog, que pode ser
/// referenciada por qualquer um dos outros quatro tipos (campo `decisoes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoArtefato {
    Us,
    Uc,
    Req,
    Ac,
    Adr,
}

impl TipoArtefato {
    pub const TODOS: [TipoArtefato; 5] = [
        TipoArtefato::Us,
        TipoArtefato::Uc,
        TipoArtefato::Req,
        TipoArtefato::Ac,
        TipoArtefato::Adr,
    ];

    /// Prefixo do ID (ex.: `US` em `US-0001`).
    pub fn prefixo(self) -> &'static str {
        match self {
            TipoArtefato::Us => "US",
            TipoArtefato::Uc => "UC",
            TipoArtefato::Req => "REQ",
            TipoArtefato::Ac => "AC",
            TipoArtefato::Adr => "ADR",
        }
    }

    /// Nome da pasta sob `docs/` (ex.: `us/`).
    pub fn pasta(self) -> &'static str {
        match self {
            TipoArtefato::Us => "us",
            TipoArtefato::Uc => "uc",
            TipoArtefato::Req => "reqs",
            TipoArtefato::Ac => "ac",
            TipoArtefato::Adr => "adr",
        }
    }

    /// Token usado em `docsdog new <tipo>` / `docsdog next <tipo>`.
    pub fn token_cli(self) -> &'static str {
        match self {
            TipoArtefato::Us => "us",
            TipoArtefato::Uc => "uc",
            TipoArtefato::Req => "req",
            TipoArtefato::Ac => "ac",
            TipoArtefato::Adr => "adr",
        }
    }

    pub fn de_prefixo(prefixo: &str) -> Option<TipoArtefato> {
        TipoArtefato::TODOS
            .into_iter()
            .find(|t| t.prefixo() == prefixo)
    }

    pub fn de_token_cli(token: &str) -> Option<TipoArtefato> {
        TipoArtefato::TODOS
            .into_iter()
            .find(|t| t.token_cli() == token)
    }
}

// ── Enums comuns (§3.4) ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Rascunho,
    Proposto,
    Aprovado,
    Implementado,
    Verificado,
    Rejeitado,
    Obsoleto,
}

impl Status {
    /// Status `rejeitado` e `obsoleto` sao inativos; os demais, ativos (§3.4).
    pub fn ativo(self) -> bool {
        !matches!(self, Status::Rejeitado | Status::Obsoleto)
    }

    pub fn como_str(self) -> &'static str {
        match self {
            Status::Rascunho => "rascunho",
            Status::Proposto => "proposto",
            Status::Aprovado => "aprovado",
            Status::Implementado => "implementado",
            Status::Verificado => "verificado",
            Status::Rejeitado => "rejeitado",
            Status::Obsoleto => "obsoleto",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Prioridade {
    Alta,
    Media,
    Baixa,
}

impl Prioridade {
    pub fn como_str(self) -> &'static str {
        match self {
            Prioridade::Alta => "alta",
            Prioridade::Media => "media",
            Prioridade::Baixa => "baixa",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Risco {
    Alto,
    Medio,
    Baixo,
}

impl Risco {
    pub fn como_str(self) -> &'static str {
        match self {
            Risco::Alto => "alto",
            Risco::Medio => "medio",
            Risco::Baixo => "baixo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Dificuldade {
    Facil,
    Nominal,
    Dificil,
}

impl Dificuldade {
    pub fn como_str(self) -> &'static str {
        match self {
            Dificuldade::Facil => "facil",
            Dificuldade::Nominal => "nominal",
            Dificuldade::Dificil => "dificil",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verificacao {
    Teste,
    Demonstracao,
    Inspecao,
    Analise,
}

impl Verificacao {
    pub fn como_str(self) -> &'static str {
        match self {
            Verificacao::Teste => "teste",
            Verificacao::Demonstracao => "demonstracao",
            Verificacao::Inspecao => "inspecao",
            Verificacao::Analise => "analise",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TipoReq {
    Funcional,
    NaoFuncional,
}

impl TipoReq {
    pub fn como_str(self) -> &'static str {
        match self {
            TipoReq::Funcional => "funcional",
            TipoReq::NaoFuncional => "nao_funcional",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Escopo {
    Local,
    Global,
}

impl Escopo {
    pub fn como_str(self) -> &'static str {
        match self {
            Escopo::Local => "local",
            Escopo::Global => "global",
        }
    }
}

/// Categorias nativas de RNF (§3.6). A lista fica aqui, em um unico lugar
/// (T-32); `docs/.spec.yaml` pode estender com `categorias_extras`, por isso
/// `categoria` e validada como `String` contra nativas+extras, nao como enum
/// fechado.
pub const CATEGORIAS_RNF_NATIVAS: &[&str] = &[
    "desempenho",
    "usabilidade",
    "fatores_humanos",
    "interface",
    "operacao",
    "modos_estados",
    "caracteristicas_fisicas",
    "condicoes_ambientais",
    "seguranca",
    "gestao_informacao",
    "politica_regulacao",
    "conformidade_normas",
    "restricao_projeto",
    "processo",
    "sustentacao_ciclo_vida",
    "embalagem_transporte",
    "confiabilidade",
    "disponibilidade",
    "manutenibilidade",
    "portabilidade",
    "reusabilidade",
    "flexibilidade",
    "transportabilidade",
    "sobrevivencia",
];

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct Metrica {
    #[serde(default)]
    pub medida: Option<String>,
    #[serde(default)]
    pub alvo: String,
    #[serde(default)]
    pub condicao: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct Atores {
    pub primario: String,
    #[serde(default)]
    pub secundarios: Vec<String>,
}

// ── Front matter por tipo ────────────────────────────────────────────
//
// Cada struct lista exatamente as chaves validas para aquele tipo (§3.4-3.5).
// Chaves de front matter que nao aparecem aqui sao "desconhecidas" para o
// tipo e viram aviso R10 — isso e verificado por `carregar` comparando as
// chaves do YAML bruto contra `campos_conhecidos(tipo)`, nao pelo serde.

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct UsFrontMatter {
    pub id: String,
    pub titulo: String,
    pub status: Status,
    pub versao: u32,
    pub responsavel: String,
    #[serde(default)]
    pub prioridade: Option<Prioridade>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub stakeholders: Vec<String>,
    #[serde(default)]
    pub epico: Option<String>,
    #[serde(default)]
    pub decisoes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct UcFrontMatter {
    pub id: String,
    pub titulo: String,
    pub status: Status,
    pub versao: u32,
    pub responsavel: String,
    #[serde(default)]
    pub prioridade: Option<Prioridade>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub atores: Atores,
    pub historias: Vec<String>,
    #[serde(default)]
    pub decisoes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct ReqFrontMatter {
    pub id: String,
    pub titulo: String,
    pub status: Status,
    pub versao: u32,
    pub responsavel: String,
    #[serde(default)]
    pub prioridade: Option<Prioridade>,
    #[serde(default)]
    pub risco: Option<Risco>,
    #[serde(default)]
    pub dificuldade: Option<Dificuldade>,
    #[serde(default)]
    pub verificacao: Option<Verificacao>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub tipo: TipoReq,
    #[serde(default)]
    pub categoria: Option<String>,
    #[serde(default)]
    pub subtipo: Option<String>,
    #[serde(default)]
    pub escopo: Option<Escopo>,
    pub origem: Vec<String>,
    #[serde(default)]
    pub deriva_de: Vec<String>,
    #[serde(default)]
    pub restringe: Vec<String>,
    #[serde(default)]
    pub depende_de: Vec<String>,
    #[serde(default)]
    pub conflita_com: Vec<String>,
    #[serde(default)]
    pub metrica: Option<Metrica>,
    #[serde(default)]
    pub decisoes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct AcFrontMatter {
    pub id: String,
    pub titulo: String,
    pub status: Status,
    pub versao: u32,
    pub responsavel: String,
    #[serde(default)]
    pub verificacao: Option<Verificacao>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub verifica: Vec<String>,
    #[serde(default)]
    pub contexto: Option<String>,
    #[serde(default)]
    pub automatizado: bool,
    #[serde(default)]
    pub teste_ref: Option<String>,
    #[serde(default)]
    pub decisoes: Vec<String>,
}

/// Extensao DocsDog (nao faz parte da SPEC ISO 29148 original). Mantem o
/// formato MADR; `substitui`/`substituida_por` cobre "superseded by".
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct AdrFrontMatter {
    pub id: String,
    pub titulo: String,
    pub status: Status,
    pub versao: u32,
    pub responsavel: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub substitui: Vec<String>,
    #[serde(default)]
    pub data_decisao: Option<String>,
    #[serde(default)]
    pub decisores: Vec<String>,
    #[serde(default)]
    pub consultados: Vec<String>,
    #[serde(default)]
    pub informados: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "artefato", rename_all = "lowercase")]
pub enum FrontMatter {
    Us(UsFrontMatter),
    Uc(UcFrontMatter),
    Req(ReqFrontMatter),
    Ac(AcFrontMatter),
    Adr(AdrFrontMatter),
}

impl FrontMatter {
    pub fn tipo(&self) -> TipoArtefato {
        match self {
            FrontMatter::Us(_) => TipoArtefato::Us,
            FrontMatter::Uc(_) => TipoArtefato::Uc,
            FrontMatter::Req(_) => TipoArtefato::Req,
            FrontMatter::Ac(_) => TipoArtefato::Ac,
            FrontMatter::Adr(_) => TipoArtefato::Adr,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            FrontMatter::Us(f) => &f.id,
            FrontMatter::Uc(f) => &f.id,
            FrontMatter::Req(f) => &f.id,
            FrontMatter::Ac(f) => &f.id,
            FrontMatter::Adr(f) => &f.id,
        }
    }

    pub fn titulo(&self) -> &str {
        match self {
            FrontMatter::Us(f) => &f.titulo,
            FrontMatter::Uc(f) => &f.titulo,
            FrontMatter::Req(f) => &f.titulo,
            FrontMatter::Ac(f) => &f.titulo,
            FrontMatter::Adr(f) => &f.titulo,
        }
    }

    pub fn status(&self) -> Status {
        match self {
            FrontMatter::Us(f) => f.status,
            FrontMatter::Uc(f) => f.status,
            FrontMatter::Req(f) => f.status,
            FrontMatter::Ac(f) => f.status,
            FrontMatter::Adr(f) => f.status,
        }
    }

    pub fn versao(&self) -> u32 {
        match self {
            FrontMatter::Us(f) => f.versao,
            FrontMatter::Uc(f) => f.versao,
            FrontMatter::Req(f) => f.versao,
            FrontMatter::Ac(f) => f.versao,
            FrontMatter::Adr(f) => f.versao,
        }
    }

    /// Relacoes de saida declaradas por este artefato: `(nome_do_campo,
    /// ids_referenciados)`. Fonte unica para `validar`, `rastrear` e
    /// `relatorio` nao precisarem casar nos 5 tipos de novo.
    pub fn relacoes_saida(&self) -> Vec<(&'static str, Vec<&str>)> {
        fn refs(ids: &[String]) -> Vec<&str> {
            ids.iter().map(String::as_str).collect()
        }

        match self {
            FrontMatter::Us(f) => vec![("decisoes", refs(&f.decisoes))],
            FrontMatter::Uc(f) => vec![
                ("historias", refs(&f.historias)),
                ("decisoes", refs(&f.decisoes)),
            ],
            FrontMatter::Req(f) => vec![
                ("origem", refs(&f.origem)),
                ("deriva_de", refs(&f.deriva_de)),
                ("restringe", refs(&f.restringe)),
                ("depende_de", refs(&f.depende_de)),
                ("conflita_com", refs(&f.conflita_com)),
                ("decisoes", refs(&f.decisoes)),
            ],
            FrontMatter::Ac(f) => {
                let mut saida = vec![("verifica", refs(&f.verifica))];
                if let Some(c) = &f.contexto {
                    saida.push(("contexto", vec![c.as_str()]));
                }
                saida.push(("decisoes", refs(&f.decisoes)));
                saida
            }
            FrontMatter::Adr(f) => vec![("substitui", refs(&f.substitui))],
        }
    }
}

// ── Tabela de relacoes (§4.1, com a extensao `decisoes`/`substitui`) ──

pub struct RelacaoDef {
    pub campo: &'static str,
    pub destinos: &'static [TipoArtefato],
    pub minimo: usize,
    /// `None` = sem limite superior.
    pub maximo: Option<usize>,
    pub inverso: &'static str,
    /// Relacao self-referencial que entra no verificador de ciclos (R11).
    pub verifica_ciclo: bool,
    /// Relacao simetrica (o inverso e o proprio campo, ex.: `conflita_com`).
    pub simetrica: bool,
}

pub const RELACOES: &[RelacaoDef] = &[
    RelacaoDef {
        campo: "historias",
        destinos: &[TipoArtefato::Us],
        minimo: 1,
        maximo: None,
        inverso: "detalhada_por",
        verifica_ciclo: false,
        simetrica: false,
    },
    RelacaoDef {
        campo: "origem",
        destinos: &[TipoArtefato::Us, TipoArtefato::Uc],
        minimo: 1,
        maximo: None,
        inverso: "origina",
        verifica_ciclo: false,
        simetrica: false,
    },
    RelacaoDef {
        campo: "deriva_de",
        destinos: &[TipoArtefato::Req],
        minimo: 0,
        maximo: None,
        inverso: "derivados",
        verifica_ciclo: true,
        simetrica: false,
    },
    RelacaoDef {
        campo: "restringe",
        destinos: &[TipoArtefato::Req, TipoArtefato::Uc],
        minimo: 0,
        maximo: None,
        inverso: "restringido_por",
        verifica_ciclo: false,
        simetrica: false,
    },
    RelacaoDef {
        campo: "depende_de",
        destinos: &[TipoArtefato::Req],
        minimo: 0,
        maximo: None,
        inverso: "dependentes",
        verifica_ciclo: true,
        simetrica: false,
    },
    RelacaoDef {
        campo: "conflita_com",
        destinos: &[TipoArtefato::Req],
        minimo: 0,
        maximo: None,
        inverso: "conflita_com",
        verifica_ciclo: false,
        simetrica: true,
    },
    RelacaoDef {
        campo: "verifica",
        destinos: &[TipoArtefato::Req],
        minimo: 1,
        maximo: None,
        inverso: "verificado_por",
        verifica_ciclo: false,
        simetrica: false,
    },
    RelacaoDef {
        campo: "contexto",
        destinos: &[TipoArtefato::Us, TipoArtefato::Uc],
        minimo: 0,
        maximo: Some(1),
        inverso: "contextualiza",
        verifica_ciclo: false,
        simetrica: false,
    },
    // Extensao DocsDog: ADR pode ser referenciada por qualquer US/UC/REQ/AC.
    RelacaoDef {
        campo: "decisoes",
        destinos: &[TipoArtefato::Adr],
        minimo: 0,
        maximo: None,
        inverso: "decide_sobre",
        verifica_ciclo: false,
        simetrica: false,
    },
    // Extensao DocsDog: cadeia de substituicao de ADRs (MADR "superseded by").
    RelacaoDef {
        campo: "substitui",
        destinos: &[TipoArtefato::Adr],
        minimo: 0,
        maximo: None,
        inverso: "substituida_por",
        verifica_ciclo: true,
        simetrica: false,
    },
];

pub fn relacao_por_campo(campo: &str) -> Option<&'static RelacaoDef> {
    RELACOES.iter().find(|r| r.campo == campo)
}

/// Chaves de front matter validas para `tipo` (usado por `carregar` para
/// detectar campo desconhecido — R10, aviso).
pub fn campos_conhecidos(tipo: TipoArtefato) -> &'static [&'static str] {
    match tipo {
        TipoArtefato::Us => &[
            "id",
            "titulo",
            "status",
            "versao",
            "responsavel",
            "prioridade",
            "tags",
            "stakeholders",
            "epico",
            "decisoes",
        ],
        TipoArtefato::Uc => &[
            "id",
            "titulo",
            "status",
            "versao",
            "responsavel",
            "prioridade",
            "tags",
            "atores",
            "historias",
            "decisoes",
        ],
        TipoArtefato::Req => &[
            "id",
            "titulo",
            "status",
            "versao",
            "responsavel",
            "prioridade",
            "risco",
            "dificuldade",
            "verificacao",
            "tags",
            "tipo",
            "categoria",
            "subtipo",
            "escopo",
            "origem",
            "deriva_de",
            "restringe",
            "depende_de",
            "conflita_com",
            "metrica",
            "decisoes",
        ],
        TipoArtefato::Ac => &[
            "id",
            "titulo",
            "status",
            "versao",
            "responsavel",
            "verificacao",
            "tags",
            "verifica",
            "contexto",
            "automatizado",
            "teste_ref",
            "decisoes",
        ],
        TipoArtefato::Adr => &[
            "id",
            "titulo",
            "status",
            "versao",
            "responsavel",
            "tags",
            "substitui",
            "data_decisao",
            "decisores",
            "consultados",
            "informados",
        ],
    }
}

/// JSON Schema (derivado via `schemars`) para o front matter de `tipo`
/// (T-15, `docsdog schema`).
pub fn schema_para(tipo: TipoArtefato) -> schemars::Schema {
    match tipo {
        TipoArtefato::Us => schemars::schema_for!(UsFrontMatter),
        TipoArtefato::Uc => schemars::schema_for!(UcFrontMatter),
        TipoArtefato::Req => schemars::schema_for!(ReqFrontMatter),
        TipoArtefato::Ac => schemars::schema_for!(AcFrontMatter),
        TipoArtefato::Adr => schemars::schema_for!(AdrFrontMatter),
    }
}

// ── Documento carregado ──────────────────────────────────────────────

/// Um artefato lido do disco: front matter tipado + corpo + metadados
/// necessarios para diagnosticos (linha de cada chave, chaves desconhecidas).
#[derive(Debug, Clone, Serialize)]
pub struct Documento {
    pub caminho: PathBuf,
    pub front_matter: FrontMatter,
    pub corpo: String,
    /// Linha (1-indexada) de cada chave de topo do front matter, quando
    /// disponivel — usado para apontar diagnosticos (T-06).
    pub linha_por_chave: HashMap<String, u32>,
    /// Chaves de topo presentes no YAML mas nao reconhecidas para o tipo
    /// (R10, nivel aviso).
    pub chaves_desconhecidas: Vec<(String, Option<u32>)>,
}

impl Documento {
    pub fn tipo(&self) -> TipoArtefato {
        self.front_matter.tipo()
    }

    pub fn id(&self) -> &str {
        self.front_matter.id()
    }

    pub fn linha_de(&self, chave: &str) -> Option<u32> {
        self.linha_por_chave.get(chave).copied()
    }
}

/// Formata um caminho para exibicao sempre com `/`, mesmo no Windows (T-30).
pub fn caminho_exibivel(caminho: &std::path::Path) -> String {
    caminho.to_string_lossy().replace('\\', "/")
}

// ── Diagnosticos (T-02b) ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Nivel {
    Aviso,
    Erro,
}

impl Nivel {
    pub fn como_str(self) -> &'static str {
        match self {
            Nivel::Erro => "erro",
            Nivel::Aviso => "aviso",
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Diagnostico {
    pub nivel: Nivel,
    /// Identificador da regra, ex.: "R3" ou "R10".
    pub regra: &'static str,
    pub arquivo: PathBuf,
    pub linha: Option<u32>,
    pub mensagem: String,
    pub dica: Option<String>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn status_ativo_exclui_rejeitado_e_obsoleto() {
        assert!(Status::Rascunho.ativo());
        assert!(Status::Aprovado.ativo());
        assert!(!Status::Rejeitado.ativo());
        assert!(!Status::Obsoleto.ativo());
    }

    #[test]
    fn categorias_rnf_nativas_tem_24_itens() {
        assert_eq!(CATEGORIAS_RNF_NATIVAS.len(), 24);
    }

    #[test]
    fn tipo_artefato_prefixo_e_pasta_sao_consistentes() {
        for tipo in TipoArtefato::TODOS {
            assert_eq!(TipoArtefato::de_prefixo(tipo.prefixo()), Some(tipo));
            assert_eq!(TipoArtefato::de_token_cli(tipo.token_cli()), Some(tipo));
        }
    }

    #[test]
    fn relacao_conflita_com_e_simetrica_e_sem_minimo() {
        let r = relacao_por_campo("conflita_com").unwrap();
        assert!(r.simetrica);
        assert_eq!(r.minimo, 0);
    }
}

#[cfg(test)]
mod testes_schema {
    use super::*;

    #[test]
    fn schema_us_tem_campos_obrigatorios() {
        let schema = schema_para(TipoArtefato::Us);
        let json = serde_json::to_string(&schema).unwrap();
        assert!(json.contains("\"id\""));
        assert!(json.contains("\"titulo\""));
        assert!(json.contains("\"status\""));
    }
}
