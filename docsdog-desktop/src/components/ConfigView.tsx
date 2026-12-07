import { useEffect, useMemo, useState } from "react";
import { PlusIcon, Trash2Icon } from "lucide-react";
import { Button } from "@/components/ui/button";
import { ComboboxMultiplo, ComboboxUnico } from "@/components/ui/combobox-campo";
import { Label } from "@/components/ui/label";
import { api, mensagemErro, type Config, type Documento } from "@/lib/api";

const IDIOMAS = [["pt-br", "Português (pt-br)"], ["en-us", "English (en-us)"]];
const REGRAS = Array.from({ length: 14 }, (_, i) => `R${i + 1}`);
const SELECT = "h-8 w-full rounded-lg border border-input bg-transparent px-2 text-sm";

function Secao({ titulo, ajuda, children }: { titulo: string; ajuda: string; children: React.ReactNode }) {
  return (
    <div className="space-y-1">
      <Label className="text-sm font-medium">{titulo}</Label>
      <p className="text-xs text-muted-foreground">{ajuda}</p>
      {children}
    </div>
  );
}

/** Formulário de `docs/.spec.yaml`: só controles estruturados, sem edição de YAML. */
export function ConfigView({ documentos, onSalvo, onErro }: {
  documentos: Documento[];
  onSalvo: (s: Awaited<ReturnType<typeof api.configSalvar>>) => void;
  onErro: (m: string) => void;
}) {
  const [orig, setOrig] = useState<Config | null>(null);
  const [cfg, setCfg] = useState<Config | null>(null);
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    api.configObter().then((c) => { setOrig(c); setCfg(c); }).catch((e) => onErro(mensagemErro(e)));
    // carrega uma vez ao abrir a página
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const sujo = useMemo(() => JSON.stringify(orig) !== JSON.stringify(cfg), [orig, cfg]);
  const ids = useMemo(
    () => documentos.map((d) => ({ value: d.front_matter.id, label: `${d.front_matter.id} — ${d.front_matter.titulo}` }))
      .sort((a, b) => a.value.localeCompare(b.value)),
    [documentos],
  );
  if (!cfg) return <p className="text-sm text-muted-foreground">Carregando configuração…</p>;
  const set = (p: Partial<Config>) => setCfg({ ...cfg, ...p });

  const salvar = async () => {
    setOcupado(true);
    try {
      const sn = await api.configSalvar(cfg);
      const nova = await api.configObter();
      setOrig(nova); setCfg(nova);
      onSalvo(sn);
    } catch (e) {
      onErro(mensagemErro(e));
    } finally {
      setOcupado(false);
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-5">
      <div className="flex items-center gap-3">
        <h1 className="flex-1 text-xl font-semibold">Configuração do projeto {sujo && <span className="text-muted-foreground">•</span>}</h1>
        <Button size="sm" variant="outline" disabled={!sujo} onClick={() => setCfg(orig)}>Descartar</Button>
        <Button size="sm" disabled={!sujo || ocupado} onClick={salvar}>Salvar</Button>
      </div>

      <Secao titulo="Idioma" ajuda="Padrão de init/new quando o idioma não é informado.">
        <select className={SELECT} value={cfg.idioma} onChange={(e) => set({ idioma: e.target.value })}>
          {IDIOMAS.map(([v, r]) => <option key={v} value={v}>{r}</option>)}
        </select>
      </Secao>

      <h2 className="border-b pt-2 text-xs font-medium uppercase text-muted-foreground">Registro do projeto</h2>
      <Secao titulo="Pessoas" ajuda="Responsáveis, stakeholders, decisores, consultados, informados e atores.">
        <ComboboxMultiplo criavel valor={cfg.pessoas} onChange={(v) => set({ pessoas: v })} opcoes={[]} placeholder="Adicionar pessoa…" />
      </Secao>
      <Secao titulo="Épicos" ajuda="Valores aceitos em `epico` nas histórias de usuário.">
        <ComboboxMultiplo criavel valor={cfg.epicos} onChange={(v) => set({ epicos: v })} opcoes={[]} placeholder="Adicionar épico…" />
      </Secao>
      <Secao titulo="Tags" ajuda="Tags usadas nos artefatos.">
        <ComboboxMultiplo criavel valor={cfg.tags} onChange={(v) => set({ tags: v })} opcoes={[]} placeholder="Adicionar tag…" />
      </Secao>

      <h2 className="border-b pt-2 text-xs font-medium uppercase text-muted-foreground">Validação</h2>
      <Secao titulo="Categorias de RNF extras" ajuda="Somam-se às categorias nativas aceitas pela regra R5.">
        <ComboboxMultiplo criavel valor={cfg.categorias_extras} onChange={(v) => set({ categorias_extras: v })} opcoes={[]} placeholder="Adicionar categoria…" />
      </Secao>
      <Secao titulo="Termos vagos extras" ajuda="Somam-se aos termos que o lint aponta como ambíguos.">
        <ComboboxMultiplo criavel valor={cfg.termos_vagos_extras} onChange={(v) => set({ termos_vagos_extras: v })} opcoes={[]} placeholder="Adicionar termo…" />
      </Secao>
      <Secao titulo="Regras ignoradas" ajuda="Silencia uma regra de validação para um artefato específico.">
        <div className="space-y-2">
          {cfg.ignorar.map((it, i) => {
            const troca = (p: Partial<typeof it>) => set({ ignorar: cfg.ignorar.map((x, j) => (j === i ? { ...x, ...p } : x)) });
            return (
              <div key={i} className="flex items-start gap-2">
                <div className="flex-1">
                  <ComboboxUnico valor={it.id || undefined} onChange={(v) => troca({ id: v ?? "" })} opcoes={ids} placeholder="Artefato…" />
                </div>
                <select className={`${SELECT} w-28`} value={it.regra} onChange={(e) => troca({ regra: e.target.value })}>
                  <option value="">Regra…</option>
                  {REGRAS.map((r) => <option key={r}>{r}</option>)}
                </select>
                <Button size="icon-sm" variant="ghost" aria-label="Remover" onClick={() => set({ ignorar: cfg.ignorar.filter((_, j) => j !== i) })}>
                  <Trash2Icon />
                </Button>
              </div>
            );
          })}
          <Button size="sm" variant="outline" onClick={() => set({ ignorar: [...cfg.ignorar, { id: "", regra: "" }] })}>
            <PlusIcon /> Adicionar
          </Button>
        </div>
      </Secao>
    </div>
  );
}
