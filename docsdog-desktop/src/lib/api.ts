import { invoke } from "@tauri-apps/api/core";

export type Tipo = "us" | "uc" | "req" | "ac" | "adr";
export const TIPOS: Tipo[] = ["us", "uc", "req", "ac", "adr"];
export const NOME_TIPO: Record<Tipo, string> = {
  us: "Histórias de usuário",
  uc: "Casos de uso",
  req: "Requisitos",
  ac: "Critérios de aceite",
  adr: "Decisões (ADR)",
};

export type FrontMatter = { artefato: Tipo; id: string; titulo: string; status: string; versao: number } & Record<string, unknown>;

export type Documento = { caminho: string; front_matter: FrontMatter; corpo: string };

export type Diagnostico = {
  nivel: "erro" | "aviso";
  regra: string;
  arquivo: string;
  linha: number | null;
  mensagem: string;
  dica: string | null;
};

/** Pessoas, épicos e tags do projeto, registrados em docs/.spec.yaml. */
export type Registro = { pessoas: string[]; epicos: string[]; tags: string[] };

export type Config = {
  idioma: string;
  categorias_extras: string[];
  termos_vagos_extras: string[];
  ignorar: { id: string; regra: string }[];
} & Registro;

export type Snapshot = {
  raiz_docs: string;
  idioma: string;
  registro: Registro;
  documentos: Documento[];
  diagnosticos: Diagnostico[];
  lint: Diagnostico[];
  erros: number;
  avisos: number;
};

export type OpcoesNovo = Partial<Record<"origem" | "historias" | "restringe" | "deriva_de" | "depende_de" | "conflita_com" | "verifica" | "decisoes" | "substitui", string[]>>;

export type No = { id: string; tipo: Tipo; titulo: string };
export type Aresta = { de: string; para: string; campo: string };
export type Grafo = { nos: No[]; arestas: Aresta[] };
export type Vinculo = { artefato: string; source: string; predicate: string; scan: string };
export type ResultadoScan = { vinculos: Vinculo[]; diagnosticos: Diagnostico[] };

export type EstadoPasta = "padronizado" | "sem_docs" | "docs_nao_padronizado";
export type Inspecao = { estado: EstadoPasta; raiz_docs: string; markdown_existentes: string[] };
export type ResultadoInit = { criados: string[]; ignorados: string[] };

export const api = {
  inspecionar: (caminho: string) => invoke<Inspecao>("inspecionar_projeto", { caminho }),
  inicializar: (caminho: string, idioma: string, exemplo: boolean) =>
    invoke<{ snapshot: Snapshot; resultado: ResultadoInit }>("inicializar_projeto", { caminho, idioma, exemplo }),
  abrirProjeto: (caminho: string) => invoke<Snapshot>("abrir_projeto", { caminho }),
  recarregar: () => invoke<Snapshot>("recarregar"),
  lerBruto: (id: string) => invoke<string>("ler_bruto", { id }),
  salvar: (a: { id: string; frontMatter: unknown; corpo: string; incrementarVersao: boolean; conteudoOriginal: string | null }) =>
    invoke<Snapshot>("salvar", a),
  obsoletar: (id: string) => invoke<Snapshot>("obsoletar", { id }),
  configObter: () => invoke<Config>("config_obter"),
  configSalvar: (config: Config) => invoke<Snapshot>("config_salvar", { config }),
  grafo: (foco: string | null = null) => invoke<Grafo>("grafo", { foco }),
  impacto: (id: string, montante: boolean) => invoke<string[]>("impacto", { id, montante }),
  escanear: (arquivos: string[]) => invoke<ResultadoScan>("escanear", { arquivos }),
  esqueleto: (tipo: Tipo, responsavel: string) => invoke<Record<string, unknown>>("esqueleto", { tipo, responsavel }),
  criarAvancado: (tipo: Tipo, campos: unknown) => invoke<{ id: string; caminho: string }>("criar_avancado", { tipo, campos }),
  criar: (a: { tipo: Tipo; titulo: string; responsavel: string; opcoes: OpcoesNovo }) =>
    invoke<{ id: string; caminho: string }>("criar", a),
};

export const mensagemErro = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e));
