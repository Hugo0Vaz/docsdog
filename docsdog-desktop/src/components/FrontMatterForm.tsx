import { useState } from "react";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import type { FrontMatter } from "@/lib/api";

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

const paraLista = (t: string) => t.split(",").map((s) => s.trim()).filter(Boolean);

/** Lista separada por vírgulas. Mantém o texto bruto enquanto se digita (senão a vírgula some a cada tecla). */
function CampoLista({ valor, onChange }: { valor: string[]; onChange: (v: string[]) => void }) {
  const [texto, setTexto] = useState(valor.join(", "));
  const [anterior, setAnterior] = useState(valor);
  // valor mudou por fora (outro documento, recarga): ressincroniza
  if (anterior !== valor && valor.join("|") !== paraLista(texto).join("|")) {
    setAnterior(valor);
    setTexto(valor.join(", "));
  } else if (anterior !== valor) {
    setAnterior(valor);
  }
  return (
    <Input value={texto} placeholder="valores separados por vírgula"
      onChange={(e) => { setTexto(e.target.value); onChange(paraLista(e.target.value)); }} />
  );
}

function Campo({ nome, valor, onChange }: { nome: string; valor: unknown; onChange: (v: unknown) => void }) {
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
  if (Array.isArray(valor)) return <CampoLista valor={valor as string[]} onChange={onChange} />;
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

export function FrontMatterForm({ valor, onChange }: { valor: FrontMatter; onChange: (v: FrontMatter) => void }) {
  const campos = Object.keys(valor).filter((k) => k !== "artefato");
  return (
    <div className="grid grid-cols-2 gap-3">
      {campos.map((nome) => (
        <div key={nome} className={nome === "titulo" ? "col-span-2" : ""}>
          <Label className="mb-1 text-xs text-muted-foreground">{nome}</Label>
          <Campo nome={nome} valor={valor[nome]} onChange={(v) => onChange({ ...valor, [nome]: v })} />
        </div>
      ))}
    </div>
  );
}
