import type { Documento } from "@/lib/api";

/** Origem (montante) e impacto (jusante) do artefato selecionado no grafo. */
export function RastreioPanel({ selecionado, montante, jusante, documentos, onSelecionar, onAbrir }: {
  selecionado: string | null;
  montante: string[];
  jusante: string[];
  documentos: Documento[];
  onSelecionar: (id: string) => void;
  onAbrir: (id: string) => void;
}) {
  if (!selecionado) {
    return <p className="text-muted-foreground">Selecione um nó em “Grafo e impacto” (ou use “Impacto” no editor) para ver origem e impacto.</p>;
  }
  const titulo = (id: string) => documentos.find((d) => d.front_matter.id === id)?.front_matter.titulo ?? "";
  return (
    <div className="space-y-3">
      <button className="flex max-w-full items-baseline gap-2 text-left hover:underline" title="Abrir no editor" onClick={() => onAbrir(selecionado)}>
        <span className="font-mono font-semibold">{selecionado}</span>
        <span className="truncate">{titulo(selecionado)}</span>
      </button>
      <div className="grid grid-cols-2 gap-4">
        <Lista titulo="Impacto (jusante)" dica="afetados se este mudar" ids={jusante} titulo_={titulo} onClick={onSelecionar} />
        <Lista titulo="Origem (montante)" dica="de onde este depende" ids={montante} titulo_={titulo} onClick={onSelecionar} />
      </div>
    </div>
  );
}

function Lista({ titulo, dica, ids, titulo_, onClick }: { titulo: string; dica: string; ids: string[]; titulo_: (id: string) => string; onClick: (id: string) => void }) {
  return (
    <section>
      <h3 className="text-xs font-medium uppercase text-muted-foreground">{titulo} · {ids.length}</h3>
      <p className="mb-1 text-xs text-muted-foreground">{dica}</p>
      {ids.length === 0 && <p className="text-xs text-muted-foreground">Nenhum.</p>}
      {ids.map((id) => (
        <button key={id} className="flex w-full gap-2 rounded px-1 py-0.5 text-left hover:bg-accent" onClick={() => onClick(id)}>
          <span className="font-mono text-xs">{id}</span><span className="truncate">{titulo_(id)}</span>
        </button>
      ))}
    </section>
  );
}
