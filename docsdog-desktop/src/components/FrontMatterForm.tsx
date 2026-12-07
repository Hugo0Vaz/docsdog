import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { ComboboxMultiplo, ComboboxUnico, type Opcao } from "@/components/ui/combobox-campo";
import type { Documento, FrontMatter, Registro, Tipo } from "@/lib/api";

const ENUMS: Record<string, string[]> = {
  status: ["rascunho", "proposto", "aprovado", "implementado", "verificado", "rejeitado", "obsoleto"],
  prioridade: ["alta", "media", "baixa"],
  risco: ["alto", "medio", "baixo"],
  dificuldade: ["facil", "nominal", "dificil"],
  verificacao: ["teste", "demonstracao", "inspecao", "analise"],
  tipo: ["funcional", "nao_funcional"],
  escopo: ["local", "global"],
};
const SOMENTE_LEITURA = new Set(["id", "artefato", "versao"]);

/** Campos que apontam para outros documentos, com os tipos de artefato aceitos. */
const REFERENCIAS: Record<string, Tipo[]> = {
  origem: ["us", "uc"],
  historias: ["us"],
  deriva_de: ["req"],
  restringe: ["req", "uc"],
  depende_de: ["req"],
  conflita_com: ["req"],
  verifica: ["req"],
  decisoes: ["adr"],
  substitui: ["adr"],
};
/** Listas de texto livre: sugere o que já existe nos demais documentos, mas aceita valores novos. */
const LISTAS_LIVRES = new Set(["tags", "stakeholders", "decisores", "consultados", "informados", "secundarios"]);
/** Texto livre com um único valor, também com sugestões. */
const UNICOS_LIVRES = new Set(["epico", "responsavel"]);

/** Campos opcionais por tipo: aparecem no form mesmo quando o documento ainda não os tem. */
const OPCIONAIS: Record<Tipo, string[]> = {
  us: ["prioridade", "tags", "stakeholders", "epico", "decisoes"],
  uc: ["prioridade", "tags", "decisoes"],
  req: ["prioridade", "risco", "dificuldade", "verificacao", "tags", "deriva_de", "restringe", "depende_de", "conflita_com", "decisoes"],
  ac: ["verificacao", "tags", "decisoes"],
  adr: ["tags", "substitui", "decisores", "consultados", "informados"],
};

type Contexto = { documentos: Documento[]; idAtual: string; registro: Registro };

const unicos = (xs: string[]) => [...new Set(xs)].sort((a, b) => a.localeCompare(b));

/** Campo -> lista project-wide de `.spec.yaml` onde seus valores ficam registrados. */
const REGISTRO: Record<string, keyof Registro> = {
  responsavel: "pessoas", stakeholders: "pessoas", decisores: "pessoas", consultados: "pessoas",
  informados: "pessoas", secundarios: "pessoas", primario: "pessoas", epico: "epicos", tags: "tags",
};

/** Opções de `campo`: o que está registrado no config somado ao que os documentos já usam. */
function valoresUsados(ctx: Contexto, campo: string): Opcao[] {
  const vistos: string[] = [...ctx.registro[REGISTRO[campo]]];
  for (const d of ctx.documentos) {
    const atores = d.front_matter.atores as { primario?: string; secundarios?: string[] } | undefined;
    const v = campo === "secundarios" ? atores?.secundarios : campo === "primario" ? atores?.primario : d.front_matter[campo];
    if (Array.isArray(v)) vistos.push(...v.filter((x): x is string => typeof x === "string"));
    else if (typeof v === "string" && v) vistos.push(v);
  }
  return unicos(vistos).map((value) => ({ value, label: value }));
}

function opcoesDeReferencia(ctx: Contexto, tipos: Tipo[]): Opcao[] {
  return ctx.documentos
    .filter((d) => tipos.includes(d.front_matter.artefato) && d.front_matter.id !== ctx.idAtual)
    .map((d) => ({ value: d.front_matter.id, label: `${d.front_matter.id} — ${d.front_matter.titulo}` }))
    .sort((a, b) => a.value.localeCompare(b.value));
}

function Campo({ nome, valor, onChange, ctx }: { nome: string; valor: unknown; onChange: (v: unknown) => void; ctx: Contexto }) {
  const lista = (valor as string[] | undefined) ?? [];
  if (REFERENCIAS[nome]) {
    return <ComboboxMultiplo valor={lista} onChange={onChange} opcoes={opcoesDeReferencia(ctx, REFERENCIAS[nome])} placeholder="Buscar documento…" />;
  }
  if (LISTAS_LIVRES.has(nome)) {
    return <ComboboxMultiplo criavel valor={lista} onChange={onChange} opcoes={valoresUsados(ctx, nome)} placeholder="Buscar ou criar…" />;
  }
  if (UNICOS_LIVRES.has(nome)) {
    return <ComboboxUnico criavel valor={(valor as string | undefined) ?? undefined} onChange={onChange} opcoes={valoresUsados(ctx, nome)} placeholder="Buscar ou criar…" />;
  }
  if (nome === "atores") {
    const a = (valor as { primario?: string; secundarios?: string[] } | undefined) ?? {};
    const set = (p: object) => onChange({ ...a, ...p });
    return (
      <div className="space-y-2">
        <ComboboxUnico criavel valor={a.primario || undefined} onChange={(v) => set({ primario: v ?? "" })}
          opcoes={valoresUsados(ctx, "primario")} placeholder="ator primário: buscar ou criar…" />
        <ComboboxMultiplo criavel valor={a.secundarios ?? []} onChange={(v) => set({ secundarios: v })}
          opcoes={valoresUsados(ctx, "secundarios")} placeholder="atores secundários: buscar ou criar…" />
      </div>
    );
  }
  if (ENUMS[nome]) {
    return (
      <select
        className="h-9 w-full rounded-md border border-input bg-transparent px-2 text-sm"
        value={(valor as string) ?? ""}
        onChange={(e) => onChange(e.target.value || undefined)}
      >
        <option value="">—</option>
        {ENUMS[nome].map((o) => (
          <option key={o}>{o}</option>
        ))}
      </select>
    );
  }
  if (Array.isArray(valor)) return <ComboboxMultiplo criavel valor={valor as string[]} onChange={onChange} opcoes={[]} placeholder="Digitar e Enter…" />;
  if (typeof valor === "boolean") {
    return <input type="checkbox" checked={valor} onChange={(e) => onChange(e.target.checked)} />;
  }
  if (valor && typeof valor === "object") {
    return (
      <Textarea
        className="font-mono text-xs"
        defaultValue={JSON.stringify(valor, null, 2)}
        onBlur={(e) => {
          try {
            onChange(JSON.parse(e.target.value));
          } catch {
            /* mantém o valor anterior até o JSON ser válido */
          }
        }}
      />
    );
  }
  return (
    <Input
      value={(valor as string | number | null | undefined) ?? ""}
      readOnly={SOMENTE_LEITURA.has(nome)}
      onChange={(e) => onChange(e.target.value === "" ? undefined : e.target.value)}
    />
  );
}

export function FrontMatterForm({ valor, onChange, documentos = [], registro = { pessoas: [], epicos: [], tags: [] } }: {
  valor: FrontMatter;
  onChange: (v: FrontMatter) => void;
  /** Documentos do projeto: fonte das opções dos campos de referência e das sugestões. */
  documentos?: Documento[];
  /** Pessoas, épicos e tags registrados em `.spec.yaml`. */
  registro?: Registro;
}) {
  const ctx: Contexto = { documentos, idAtual: valor.id ?? "", registro };
  const presentes = Object.keys(valor).filter((k) => k !== "artefato");
  const campos = [...presentes, ...(OPCIONAIS[valor.artefato] ?? []).filter((k) => !presentes.includes(k))];
  return (
    <div className="grid grid-cols-2 gap-3">
      {campos.map((nome) => (
        <div key={nome} className={nome === "titulo" ? "col-span-2" : ""}>
          <Label className="mb-1 text-xs text-muted-foreground">{nome}</Label>
          <Campo nome={nome} valor={valor[nome]} ctx={ctx} onChange={(v) => onChange({ ...valor, [nome]: v })} />
        </div>
      ))}
    </div>
  );
}
