import { useEffect, useState } from "react";
import { FrontMatterForm } from "@/components/FrontMatterForm";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { ComboboxMultiplo, ComboboxUnico } from "@/components/ui/combobox-campo";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { api, mensagemErro, NOME_TIPO, TIPOS, type Documento, type Registro, type FrontMatter, type OpcoesNovo, type Tipo } from "@/lib/api";

/** Campo de relação obrigatório por tipo, preenchido no modo simples (US não exige nenhum). */
const RELACAO: Partial<Record<Tipo, { campo: keyof OpcoesNovo; rotulo: string; tipos: Tipo[] }>> = {
  uc: { campo: "historias", rotulo: "Histórias (US-…)", tipos: ["us"] },
  req: { campo: "origem", rotulo: "Origem (US/UC-…)", tipos: ["us", "uc"] },
  ac: { campo: "verifica", rotulo: "Verifica (REQ-…)", tipos: ["req"] },
};

const opcoesRef = (docs: Documento[], tipos: Tipo[]) =>
  docs.filter((d) => tipos.includes(d.front_matter.artefato))
    .map((d) => ({ value: d.front_matter.id, label: `${d.front_matter.id} — ${d.front_matter.titulo}` }));

export function NovoDialog({ aberto, documentos, registro, onClose, onCriar, onCriarAvancado }: {
  aberto: boolean;
  documentos: Documento[];
  registro: Registro;
  onClose: () => void;
  onCriar: (a: { tipo: Tipo; titulo: string; responsavel: string; opcoes: OpcoesNovo }) => Promise<void>;
  onCriarAvancado: (tipo: Tipo, campos: unknown) => Promise<void>;
}) {
  const [tipo, setTipo] = useState<Tipo>("us");
  const [titulo, setTitulo] = useState("");
  const [responsavel, setResponsavel] = useState("");
  const [rel, setRel] = useState<string[]>([]);
  const [avancado, setAvancado] = useState(false);
  const [campos, setCampos] = useState<FrontMatter | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const r = RELACAO[tipo];

  // Ao ligar o modo avançado ou trocar o tipo, parte de um esqueleto novo, levando título/responsável já digitados.
  useEffect(() => {
    if (!avancado) return;
    api.esqueleto(tipo, responsavel || "PREENCHER")
      .then((e) => setCampos({ ...e, titulo: titulo || e.titulo } as FrontMatter))
      .catch((x) => setErro(mensagemErro(x)));
    // titulo/responsavel entram só como valor inicial
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [avancado, tipo]);

  const enviar = async () => {
    setOcupado(true);
    setErro(null);
    try {
      if (avancado && campos) await onCriarAvancado(tipo, campos);
      else {
        await onCriar({
          tipo, titulo, responsavel: responsavel || "PREENCHER",
          opcoes: r ? { [r.campo]: rel } : {},
        });
      }
      setTitulo(""); setRel([]); setAvancado(false); setCampos(null);
    } catch (e) {
      setErro(mensagemErro(e));
    } finally {
      setOcupado(false);
    }
  };

  const tituloAtual = avancado ? String(campos?.titulo ?? "") : titulo;

  return (
    <Dialog open={aberto} onOpenChange={(o) => !o && onClose()}>
      <DialogContent className={avancado ? "max-h-[90vh] overflow-auto sm:max-w-2xl" : undefined}>
        <DialogHeader><DialogTitle>Novo artefato</DialogTitle></DialogHeader>
        <div className="space-y-3">
          <div>
            <Label className="mb-1">Tipo</Label>
            <select className="h-9 w-full rounded-md border border-input bg-transparent px-2 text-sm" value={tipo} onChange={(e) => setTipo(e.target.value as Tipo)}>
              {TIPOS.map((t) => <option key={t} value={t}>{t.toUpperCase()} — {NOME_TIPO[t]}</option>)}
            </select>
          </div>

          {avancado ? (
            campos && <FrontMatterForm valor={campos} documentos={documentos} registro={registro} onChange={setCampos} />
          ) : (
            <>
              <div><Label className="mb-1">Título</Label><Input value={titulo} onChange={(e) => setTitulo(e.target.value)} /></div>
              <div><Label className="mb-1">Responsável</Label><ComboboxUnico criavel valor={responsavel || undefined} onChange={(v) => setResponsavel(v ?? "")} placeholder="Buscar ou criar…"
                opcoes={[...new Set([...registro.pessoas, ...documentos.map((d) => String(d.front_matter.responsavel ?? ""))].filter(Boolean))].sort().map((v) => ({ value: v, label: v }))} /></div>
              {r && <div><Label className="mb-1">{r.rotulo}</Label><ComboboxMultiplo valor={rel} onChange={setRel} placeholder="Buscar documento…" opcoes={opcoesRef(documentos, r.tipos)} /></div>}
            </>
          )}

          {erro && <p className="text-sm text-destructive">{erro}</p>}
          <div className="flex items-center justify-between">
            <label className="flex items-center gap-2 text-sm">
              <input type="checkbox" checked={avancado} onChange={(e) => {
                // ao voltar ao modo simples, leva o título editado no formulário
                if (!e.target.checked && campos) { setTitulo(String(campos.titulo ?? "")); setResponsavel(String(campos.responsavel ?? "")); }
                setAvancado(e.target.checked);
              }} />
              Avançado (preencher todo o front matter)
            </label>
            <Button disabled={!tituloAtual.trim() || ocupado || (avancado && !campos)} onClick={enviar}>Criar</Button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
