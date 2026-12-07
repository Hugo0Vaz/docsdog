import { useEffect, useMemo, useState } from "react";
import { api, mensagemErro, NOME_TIPO, TIPOS, type Grafo, type Tipo } from "@/lib/api";

const LARG = 200, ALT = 40, GAP_X = 90, GAP_Y = 16;
const COR: Record<Tipo, string> = { us: "#2563eb", uc: "#7c3aed", req: "#059669", ac: "#d97706", adr: "#64748b" };

/** Grafo em colunas por tipo (US → UC → REQ → AC, ADR à parte). Clicar num nó mostra o impacto. */
export function GrafoView({ selecionado, montante, jusante, onSelecionar, onAbrir, versao }: {
  selecionado: string | null;
  /** Origem e impacto do nó selecionado (a lista completa fica no painel inferior). */
  montante: string[];
  jusante: string[];
  onSelecionar: (id: string | null) => void;
  onAbrir: (id: string) => void;
  versao: unknown;
}) {
  const [g, setG] = useState<Grafo | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  useEffect(() => { api.grafo().then(setG).catch((e) => setErro(mensagemErro(e))); }, [versao]);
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

  return (
    <div className="space-y-2">
      <p className="text-xs text-muted-foreground">Clique num nó para ver origem e impacto no painel inferior. Duplo clique abre no editor.</p>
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
    </div>
  );
}
