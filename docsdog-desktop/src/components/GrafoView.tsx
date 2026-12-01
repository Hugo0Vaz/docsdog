import { useEffect, useMemo, useState } from "react";
import { Button } from "@/components/ui/button";
import { api, mensagemErro, NOME_TIPO, TIPOS, type Grafo, type Tipo } from "@/lib/api";

const LARG = 200, ALT = 40, GAP_X = 90, GAP_Y = 16;
const COR: Record<Tipo, string> = { us: "#2563eb", uc: "#7c3aed", req: "#059669", ac: "#d97706", adr: "#64748b" };

/** Grafo em colunas por tipo (US → UC → REQ → AC, ADR à parte). Clicar num nó mostra o impacto. */
export function GrafoView({ selecionado, onSelecionar, onAbrir, versao }: {
  selecionado: string | null;
  onSelecionar: (id: string | null) => void;
  onAbrir: (id: string) => void;
  versao: unknown;
}) {
  const [g, setG] = useState<Grafo | null>(null);
  const [montante, setMontante] = useState<string[]>([]);
  const [jusante, setJusante] = useState<string[]>([]);
  const [erro, setErro] = useState<string | null>(null);

  useEffect(() => { api.grafo().then(setG).catch((e) => setErro(mensagemErro(e))); }, [versao]);
  useEffect(() => {
    if (!selecionado) { setMontante([]); setJusante([]); return; }
    Promise.all([api.impacto(selecionado, true), api.impacto(selecionado, false)])
      .then(([m, j]) => { setMontante(m); setJusante(j); })
      .catch((e) => setErro(mensagemErro(e)));
  }, [selecionado, versao]);

  const pos = useMemo(() => {
    const m = new Map<string, { x: number; y: number }>();
    if (!g) return m;
    TIPOS.forEach((t, col) => {
      g.nos.filter((n) => n.tipo === t).sort((a, b) => a.id.localeCompare(b.id))
        .forEach((n, i) => m.set(n.id, { x: col * (LARG + GAP_X), y: i * (ALT + GAP_Y) }));
    });
    return m;
  }, [g]);

  if (erro) return <p className="text-sm text-destructive">{erro}</p>;
  if (!g) return <p className="text-muted-foreground">Carregando…</p>;

  const ativos = new Set(selecionado ? [selecionado, ...montante, ...jusante] : []);
  const dim = (id: string) => selecionado && !ativos.has(id);
  const linhas = Math.max(1, ...TIPOS.map((t) => g.nos.filter((n) => n.tipo === t).length));
  const W = TIPOS.length * (LARG + GAP_X), H = linhas * (ALT + GAP_Y) + 30;
  const titulo = (id: string) => g.nos.find((n) => n.id === id)?.titulo ?? "";

  return (
    <div className="grid grid-cols-[1fr_260px] gap-4">
      <div className="overflow-auto rounded-md border">
        <svg width={W} height={H + 24} className="block" onClick={() => onSelecionar(null)}>
          {TIPOS.map((t, col) => (
            <text key={t} x={col * (LARG + GAP_X)} y={14} className="fill-muted-foreground text-[11px] uppercase">{NOME_TIPO[t]}</text>
          ))}
          <g transform="translate(0,24)">
            {g.arestas.map((a, i) => {
              const p = pos.get(a.de), q = pos.get(a.para);
              if (!p || !q) return null;
              const ida = p.x <= q.x;
              const x1 = ida ? p.x + LARG : p.x, x2 = ida ? q.x : q.x + LARG;
              const y1 = p.y + ALT / 2, y2 = q.y + ALT / 2, dx = (x2 - x1) / 2 || 40;
              const on = selecionado && ativos.has(a.de) && ativos.has(a.para);
              return (
                <path key={i} d={`M${x1},${y1} C${x1 + dx},${y1} ${x2 - dx},${y2} ${x2},${y2}`}
                  fill="none" stroke={on ? "#f59e0b" : "currentColor"} strokeWidth={on ? 2 : 1}
                  opacity={selecionado ? (on ? 1 : 0.08) : 0.3}><title>{`${a.de} —${a.campo}→ ${a.para}`}</title></path>
              );
            })}
            {g.nos.map((n) => {
              const p = pos.get(n.id)!;
              return (
                <g key={n.id} transform={`translate(${p.x},${p.y})`} opacity={dim(n.id) ? 0.25 : 1}
                  className="cursor-pointer" onClick={(e) => { e.stopPropagation(); onSelecionar(n.id); }}
                  onDoubleClick={() => onAbrir(n.id)}>
                  <rect width={LARG} height={ALT} rx={6} className="fill-card" stroke={COR[n.tipo]} strokeWidth={n.id === selecionado ? 3 : 1.5} />
                  <text x={8} y={16} className="fill-foreground text-[11px] font-mono font-semibold">{n.id}</text>
                  <text x={8} y={31} className="fill-muted-foreground text-[11px]">{n.titulo.length > 30 ? n.titulo.slice(0, 29) + "…" : n.titulo}</text>
                  <title>{`${n.id} — ${n.titulo}`}</title>
                </g>
              );
            })}
          </g>
        </svg>
      </div>

      <aside className="space-y-3 text-sm">
        {selecionado ? (
          <>
            <div className="flex items-center gap-2">
              <span className="font-mono font-semibold">{selecionado}</span>
              <Button size="sm" variant="outline" onClick={() => onAbrir(selecionado)}>Abrir</Button>
            </div>
            <Lista titulo="Impacto (jusante)" dica="afetados se este mudar" ids={jusante} titulo_={titulo} onClick={onSelecionar} />
            <Lista titulo="Origem (montante)" dica="de onde este depende" ids={montante} titulo_={titulo} onClick={onSelecionar} />
          </>
        ) : (
          <p className="text-muted-foreground">Clique num nó para ver o impacto. Duplo clique abre no editor.</p>
        )}
      </aside>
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
