import { ChevronDownIcon, CircleXIcon, FileTextIcon, TriangleAlertIcon, ChevronRightIcon, PanelLeftCloseIcon, PanelLeftOpenIcon, PlusIcon, RefreshCwIcon } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useMemo, useState } from "react";
import { CorpoEditor } from "@/components/CorpoEditor";
import { FrontMatterForm } from "@/components/FrontMatterForm";
import { AbrirMenu } from "@/components/AbrirMenu";
import { ConfigView } from "@/components/ConfigView";
import { GrafoView } from "@/components/GrafoView";
import { RastreioPanel } from "@/components/RastreioPanel";
import { ScanView } from "@/components/ScanView";
import { InicializarDialog } from "@/components/InicializarDialog";
import { NovoDialog } from "@/components/NovoDialog";
import { Badge } from "@/components/reui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { api, mensagemErro, NOME_TIPO, TIPOS, type Diagnostico, type Documento, type Inspecao, type FrontMatter, type Snapshot } from "@/lib/api";

/** Estado booleano lembrado entre sessões. */
function usePersistido(chave: string, inicial: boolean) {
  const [v, setV] = useState(() => {
    try { const g = localStorage.getItem(chave); return g === null ? inicial : g === "1"; } catch { return inicial; }
  });
  useEffect(() => { try { localStorage.setItem(chave, v ? "1" : "0"); } catch { /* sem storage */ } }, [chave, v]);
  return [v, setV] as const;
}

export default function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [selId, setSelId] = useState<string | null>(null);
  const [fm, setFm] = useState<FrontMatter | null>(null);
  const [corpo, setCorpo] = useState("");
  const [original, setOriginal] = useState<string | null>(null);
  const [sujo, setSujo] = useState(false);
  const [incVersao, setIncVersao] = useState(true);
  const [busca, setBusca] = useState("");
  const [novo, setNovo] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [aba, setAba] = useState<"editor" | "grafo" | "scan" | "config">("editor");
  const [scans, setScans] = useState<string[]>([]);
  const [pendente, setPendente] = useState<{ caminho: string; inspecao: Inspecao } | null>(null);
  const [foco, setFocoBruto] = useState<string | null>(null);
  const [montante, setMontante] = useState<string[]>([]);
  const [jusante, setJusante] = useState<string[]>([]);
  const [abaInferior, setAbaInferior] = useState<"problemas" | "rastreio">("problemas");
  const [navAberta, setNavAberta] = usePersistido("docsdog.navAberta", true);
  const [probAberto, setProbAberto] = usePersistido("docsdog.probAberto", true);

  /** Escolher um artefato para análise abre o painel inferior na aba de rastreio. */
  const setFoco = (id: string | null) => {
    setFocoBruto(id);
    if (id) { setAbaInferior("rastreio"); setProbAberto(true); }
  };

  useEffect(() => {
    if (!foco || !snap) { setMontante([]); setJusante([]); return; }
    Promise.all([api.impacto(foco, true), api.impacto(foco, false)])
      .then(([m, j]) => { setMontante(m); setJusante(j); })
      .catch((e) => setMsg(mensagemErro(e)));
  }, [foco, snap]);

  const doc = useMemo(() => snap?.documentos.find((d) => d.front_matter.id === selId) ?? null, [snap, selId]);

  const carregarDoc = useCallback(async (d: Documento) => {
    setSelId(d.front_matter.id);
    setFocoBruto(d.front_matter.id); // o rastreio acompanha o artefato aberto (sem trocar de aba inferior)
    setFm(d.front_matter);
    setCorpo(d.corpo);
    setSujo(false);
    setOriginal(await api.lerBruto(d.front_matter.id).catch(() => null));
  }, []);

  const tentar = async (f: () => Promise<void>) => {
    try { setMsg(null); await f(); } catch (e) { setMsg(mensagemErro(e)); }
  };

  /** "existente": a pasta já deve usar o padrão. "novo": oferece criar a estrutura (e abre direto se já existir). */
  const abrirPasta = (modo: "existente" | "novo") => tentar(async () => {
    const dir = await open({
      directory: true,
      title: modo === "novo" ? "Escolha a pasta do novo projeto" : "Escolha a pasta do projeto existente",
    });
    if (typeof dir !== "string") return;
    const inspecao = await api.inspecionar(dir);
    if (inspecao.estado === "padronizado") {
      setSnap(await api.abrirProjeto(dir)); setSelId(null); setFm(null);
    } else if (modo === "existente") {
      throw new Error("Esta pasta ainda não usa o padrão DocsDog. Use “Abrir novo projeto…” para criar a estrutura nela.");
    } else {
      setPendente({ caminho: dir, inspecao });
    }
  });

  const inicializar = (idioma: string, exemplo: boolean) => tentar(async () => {
    if (!pendente) return;
    const r = await api.inicializar(pendente.caminho, idioma, exemplo);
    setSnap(r.snapshot); setSelId(null); setFm(null); setAba("editor"); setPendente(null);
  });

  const salvar = useCallback(() => tentar(async () => {
    if (!fm || !selId) return;
    const s = await api.salvar({ id: selId, frontMatter: fm, corpo, incrementarVersao: incVersao, conteudoOriginal: original });
    setSnap(s);
    const novoDoc = s.documentos.find((d) => d.front_matter.id === selId);
    if (novoDoc) await carregarDoc(novoDoc);
  }), [fm, selId, corpo, incVersao, original, carregarDoc]);

  useEffect(() => {
    const h = (e: KeyboardEvent) => { if ((e.ctrlKey || e.metaKey) && e.key === "s") { e.preventDefault(); if (sujo) salvar(); } };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, [sujo, salvar]);

  const recarregar = () => tentar(async () => {
    const s = await api.recarregar();
    setSnap(s);
    const d = s.documentos.find((x) => x.front_matter.id === selId);
    if (d) await carregarDoc(d);
  });

  /** Executa a criação; em sucesso recarrega, fecha o diálogo e abre o novo artefato. Erros sobem para o diálogo exibir. */
  const depoisDeCriar = async (criar: () => Promise<{ id: string }>) => {
    const r = await criar();
    const s = await api.recarregar();
    setSnap(s); setNovo(false); setAba("editor");
    const d = s.documentos.find((x) => x.front_matter.id === r.id);
    if (d) await carregarDoc(d);
  };

  const abrirNoEditor = (id: string) => {
    const d = snap?.documentos.find((x) => x.front_matter.id === id);
    if (d) { setAba("editor"); carregarDoc(d); }
  };

  const diagDoc = (snap?.diagnosticos ?? []).filter((d) => doc && d.arquivo === doc.caminho);
  const filtrados = (snap?.documentos ?? []).filter((d) =>
    `${d.front_matter.id} ${d.front_matter.titulo}`.toLowerCase().includes(busca.toLowerCase()));
  const porArquivo = (d: Diagnostico) => snap?.documentos.find((x) => x.caminho === d.arquivo);

  if (!snap) {
    return (
      <div className="flex h-screen flex-col items-center justify-center gap-4">
        <h1 className="text-2xl font-semibold">DocsDog</h1>
        <AbrirMenu rotulo="Abrir projeto" variant="default" onExistente={() => abrirPasta("existente")} onNovo={() => abrirPasta("novo")} />
        {msg && <p className="text-sm text-destructive">{msg}</p>}
        <InicializarDialog pendente={pendente} onClose={() => setPendente(null)} onConfirmar={inicializar} />
      </div>
    );
  }

  return (
    <div className={`grid h-screen ${navAberta ? "grid-cols-[320px_1fr]" : "grid-cols-[40px_1fr]"} ${probAberto ? "grid-rows-[1fr_200px]" : "grid-rows-[1fr_32px]"}`}>
      {!navAberta && (
        <aside className="row-span-2 flex flex-col items-center gap-2 border-r py-2">
          <Button size="icon-sm" variant="ghost" title="Expandir navegação" aria-label="Expandir navegação" onClick={() => setNavAberta(true)}>
            <PanelLeftOpenIcon />
          </Button>
          <Button size="icon-sm" title="Novo Artefato" aria-label="Novo Artefato" onClick={() => setNovo(true)}>
            <PlusIcon />
          </Button>
          <AbrirMenu compacto onExistente={() => abrirPasta("existente")} onNovo={() => abrirPasta("novo")} />
          <div className="mt-auto flex flex-col items-center gap-3 pb-1 text-xs">
            <span className="flex flex-col items-center text-muted-foreground" title={`${snap.documentos.length} artefatos`}>
              <FileTextIcon className="size-4" />{snap.documentos.length}
            </span>
            <span className={`flex flex-col items-center ${snap.erros ? "text-destructive" : "text-muted-foreground"}`} title={`${snap.erros} erro(s)`}>
              <CircleXIcon className="size-4" />{snap.erros}
            </span>
            <span className={`flex flex-col items-center ${snap.avisos ? "text-warning-foreground" : "text-muted-foreground"}`} title={`${snap.avisos} aviso(s)`}>
              <TriangleAlertIcon className="size-4" />{snap.avisos}
            </span>
          </div>
          <Button size="icon-sm" variant="ghost" title="Recarregar" aria-label="Recarregar" onClick={recarregar}>
            <RefreshCwIcon />
          </Button>
        </aside>
      )}
      <aside className={`row-span-2 flex-col border-r ${navAberta ? "flex" : "hidden"}`}>
        <div className="flex items-center gap-2 p-3">
          <Button size="icon-sm" variant="ghost" title="Recolher navegação" aria-label="Recolher navegação" onClick={() => setNavAberta(false)}>
            <PanelLeftCloseIcon />
          </Button>
          <Button size="sm" onClick={() => setNovo(true)}>Novo Artefato</Button>
          <AbrirMenu onExistente={() => abrirPasta("existente")} onNovo={() => abrirPasta("novo")} />
        </div>
        <div className="px-3 pb-2"><Input placeholder="Buscar…" value={busca} onChange={(e) => setBusca(e.target.value)} /></div>
        <div className="flex-1 overflow-auto px-2 pb-2">
          {TIPOS.map((t) => {
            const lista = filtrados.filter((d) => d.front_matter.artefato === t);
            if (!lista.length) return null;
            return (
              <section key={t} className="mb-3">
                <h2 className="px-2 py-1 text-xs font-medium uppercase text-muted-foreground">{NOME_TIPO[t]}</h2>
                {lista.map((d) => (
                  <button key={d.caminho} onClick={() => carregarDoc(d)}
                    className={`flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-accent ${d.front_matter.id === selId ? "bg-accent" : ""}`}>
                    <span className="font-mono text-xs">{d.front_matter.id}</span>
                    <span className="flex-1 truncate">{d.front_matter.titulo}</span>
                    <Badge variant="outline" size="sm">{d.front_matter.status}</Badge>
                  </button>
                ))}
              </section>
            );
          })}
        </div>
        <div className="flex items-center gap-1 border-t p-2 text-xs text-muted-foreground">
          <span className="flex-1">{snap.documentos.length} artefatos · {snap.erros} erro(s) · {snap.avisos} aviso(s)</span>
          <Button size="icon-sm" variant="ghost" title="Recarregar" aria-label="Recarregar" onClick={recarregar}>
            <RefreshCwIcon />
          </Button>
        </div>
      </aside>

      <main className="overflow-auto p-4">
        {msg && <p className="mb-2 rounded-md border border-destructive p-2 text-sm text-destructive">{msg}</p>}
        <div className="mb-4 flex gap-1 border-b">
          {([["editor", "Editor"], ["grafo", "Grafo e impacto"], ["scan", "Scan de código"], ["config", "Configuração"]] as const).map(([k, rot]) => (
            <button key={k} onClick={() => setAba(k)}
              className={`px-3 py-1.5 text-sm ${aba === k ? "border-b-2 border-primary font-medium" : "text-muted-foreground"}`}>{rot}</button>
          ))}
        </div>
        {aba === "config" ? (
          <ConfigView documentos={snap.documentos} onSalvo={(sn) => { setSnap(sn); setMsg(null); }} onErro={(m) => setMsg(m)} />
        ) : aba === "grafo" ? (
          <GrafoView selecionado={foco} montante={montante} jusante={jusante} onSelecionar={setFoco} onAbrir={abrirNoEditor} versao={snap} />
        ) : aba === "scan" ? (
          <ScanView arquivos={scans} setArquivos={setScans} documentos={snap.documentos} onAbrir={abrirNoEditor} />
        ) : fm && doc ? (
          <div className="mx-auto max-w-3xl space-y-4">
            <div className="flex items-center gap-3">
              <h1 className="flex-1 text-xl font-semibold">{fm.id} {sujo && <span className="text-muted-foreground">•</span>}</h1>
              <label className="flex items-center gap-1 text-xs"><input type="checkbox" checked={incVersao} onChange={(e) => setIncVersao(e.target.checked)} />incrementar versão</label>
              <Button size="sm" variant="outline" onClick={() => { setFoco(fm.id); setAba("grafo"); }}>Impacto</Button>
              <Button size="sm" variant="outline" onClick={() => tentar(async () => { setSnap(await api.obsoletar(fm.id)); })}>Obsoletar</Button>
              <Button size="sm" disabled={!sujo} onClick={salvar}>Salvar (Ctrl+S)</Button>
            </div>
            <FrontMatterForm valor={fm} documentos={snap.documentos} registro={snap.registro} onChange={(v) => { setFm(v); setSujo(true); }} />
            <CorpoEditor chave={`${fm.id}:${original?.length ?? 0}:${doc.corpo.length}`} valor={corpo} onChange={(m) => { setCorpo(m); setSujo(true); }} />
          </div>
        ) : (
          snap.documentos.length === 0 ? (
            <div className="mx-auto mt-20 max-w-md space-y-3 text-center">
              <p className="font-medium">Este projeto ainda não tem artefatos.</p>
              <p className="text-sm text-muted-foreground">
                Comece por uma história de usuário (US) descrevendo o que as pessoas precisam. Depois derive casos de uso, requisitos e critérios de aceite a partir dela.
              </p>
              <Button onClick={() => setNovo(true)}>Criar primeira história (US)</Button>
            </div>
          ) : <p className="mt-20 text-center text-muted-foreground">Selecione um artefato.</p>
        )}
      </main>

      <section className={`border-t text-sm ${probAberto ? "overflow-auto px-3 pb-3" : "overflow-hidden px-3"}`}>
        <div className="sticky top-0 flex items-center gap-1 bg-background text-xs font-medium uppercase text-muted-foreground" style={{ height: 31 }}>
          <button className="rounded p-0.5 hover:text-foreground" aria-label={probAberto ? "Recolher painel" : "Expandir painel"}
            aria-expanded={probAberto} onClick={() => setProbAberto(!probAberto)}>
            {probAberto ? <ChevronDownIcon className="size-3.5" /> : <ChevronRightIcon className="size-3.5" />}
          </button>
          {([["problemas", `Problemas (${(doc ? diagDoc : snap.diagnosticos).length})`], ["rastreio", foco ? `Rastreio (${foco})` : "Rastreio"]] as const).map(([k, rot]) => (
            <button key={k} onClick={() => { setAbaInferior(k); setProbAberto(true); }}
              className={`px-2 py-1 ${abaInferior === k ? "border-b-2 border-primary text-foreground" : "hover:text-foreground"}`}>{rot}</button>
          ))}
        </div>
        {probAberto && abaInferior === "problemas" && (
          <>
            {(doc ? diagDoc : snap.diagnosticos).map((d, i) => (
              <button key={i} className="flex w-full gap-2 py-0.5 text-left hover:bg-accent"
                onClick={() => { const x = porArquivo(d); if (x) carregarDoc(x); }}>
                <Badge variant={d.nivel === "erro" ? "destructive" : "warning"} size="sm">{d.regra}</Badge>
                <span>{d.mensagem}{d.linha ? ` (linha ${d.linha})` : ""}{d.dica ? ` — ${d.dica}` : ""}</span>
              </button>
            ))}
            {(doc ? diagDoc : snap.diagnosticos).length === 0 && <p className="text-muted-foreground">Nenhum problema{doc ? ` em ${doc.front_matter.id}` : ""}.</p>}
          </>
        )}
        {probAberto && abaInferior === "rastreio" && (
          <RastreioPanel selecionado={foco} montante={montante} jusante={jusante} documentos={snap.documentos}
            onSelecionar={setFoco} onAbrir={abrirNoEditor} />
        )}
      </section>

      <InicializarDialog pendente={pendente} onClose={() => setPendente(null)} onConfirmar={inicializar} />
      <NovoDialog aberto={novo} documentos={snap.documentos} registro={snap.registro} onClose={() => setNovo(false)}
        onCriar={(a) => depoisDeCriar(() => api.criar(a))}
        onCriarAvancado={(tipo, campos) => depoisDeCriar(() => api.criarAvancado(tipo, campos))} />
    </div>
  );
}
