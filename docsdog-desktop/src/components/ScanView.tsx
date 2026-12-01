import { open } from "@tauri-apps/plugin-dialog";
import { useMemo, useState } from "react";
import { Badge } from "@/components/reui/badge";
import { Button } from "@/components/ui/button";
import { api, mensagemErro, type Documento, type ResultadoScan } from "@/lib/api";

/** Cruza scans prontos do CoreSPT com os artefatos: vínculos código↔documento e diagnósticos RC1–RC4. */
export function ScanView({ arquivos, setArquivos, documentos, onAbrir }: {
  arquivos: string[];
  setArquivos: (a: string[]) => void;
  documentos: Documento[];
  onAbrir: (id: string) => void;
}) {
  const [res, setRes] = useState<ResultadoScan | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  const rodar = async (lista: string[]) => {
    try { setErro(null); setRes(lista.length ? await api.escanear(lista) : null); } catch (e) { setErro(mensagemErro(e)); }
  };
  const escolher = async () => {
    const r = await open({ multiple: true, title: "Escolha scans do CoreSPT (.json)", filters: [{ name: "Scan JSON", extensions: ["json"] }] });
    if (Array.isArray(r)) { setArquivos(r); await rodar(r); }
  };

  const porArtefato = useMemo(() => {
    const m = new Map<string, NonNullable<typeof res>["vinculos"]>();
    res?.vinculos.forEach((v) => m.set(v.artefato, [...(m.get(v.artefato) ?? []), v]));
    return [...m.entries()];
  }, [res]);
  const titulo = (id: string) => documentos.find((d) => d.front_matter.id === id)?.front_matter.titulo ?? "";

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2">
        <Button size="sm" onClick={escolher}>Selecionar scans…</Button>
        {arquivos.length > 0 && <Button size="sm" variant="outline" onClick={() => rodar(arquivos)}>Reexecutar</Button>}
        <span className="truncate text-xs text-muted-foreground">{arquivos.length ? arquivos.join(", ") : "Nenhum scan selecionado."}</span>
      </div>
      {erro && <p className="text-sm text-destructive">{erro}</p>}
      {res && (
        <>
          <p className="text-sm text-muted-foreground">
            {res.vinculos.length} vínculo(s) em {porArtefato.length} artefato(s) · {res.diagnosticos.length} diagnóstico(s)
          </p>
          <section>
            <h2 className="mb-1 text-xs font-medium uppercase text-muted-foreground">Diagnósticos</h2>
            {res.diagnosticos.length === 0 && <p className="text-sm text-muted-foreground">Nenhum.</p>}
            {res.diagnosticos.map((d, i) => {
              const id = documentos.find((x) => x.caminho === d.arquivo)?.front_matter.id;
              return (
                <button key={i} disabled={!id} onClick={() => id && onAbrir(id)} className="flex w-full gap-2 py-0.5 text-left text-sm enabled:hover:bg-accent">
                  <Badge variant={d.nivel === "erro" ? "destructive" : "warning"} size="sm">{d.regra}</Badge>
                  <span>{d.mensagem}</span>
                </button>
              );
            })}
          </section>
          <section>
            <h2 className="mb-1 text-xs font-medium uppercase text-muted-foreground">Código vinculado</h2>
            {porArtefato.map(([id, vs]) => (
              <div key={id} className="mb-3">
                <button className="font-medium hover:underline" onClick={() => onAbrir(id)}>
                  <span className="font-mono text-xs">{id}</span> {titulo(id)}
                </button>
                {vs.map((v, i) => (
                  <div key={i} className="ml-4 flex gap-2 font-mono text-xs">
                    <Badge variant="secondary" size="sm">{v.predicate}</Badge>{v.source}
                  </div>
                ))}
              </div>
            ))}
          </section>
        </>
      )}
    </div>
  );
}
