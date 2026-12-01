import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import type { Inspecao } from "@/lib/api";

/** Oferece criar a estrutura do padrão quando a pasta escolhida ainda não a tem. */
export function InicializarDialog({ pendente, onClose, onConfirmar }: {
  pendente: { caminho: string; inspecao: Inspecao } | null;
  onClose: () => void;
  onConfirmar: (idioma: string, exemplo: boolean) => void;
}) {
  const [idioma, setIdioma] = useState("pt-br");
  const [exemplo, setExemplo] = useState(false);
  const existentes = pendente?.inspecao.markdown_existentes.length ?? 0;
  const semDocs = pendente?.inspecao.estado === "sem_docs";

  return (
    <Dialog open={!!pendente} onOpenChange={(o) => !o && onClose()}>
      <DialogContent>
        <DialogHeader><DialogTitle>Este projeto não usa o padrão DocsDog</DialogTitle></DialogHeader>
        {pendente && (
          <div className="space-y-3 text-sm">
            <p className="break-all font-mono text-xs text-muted-foreground">{pendente.caminho}</p>
            <p>
              {semDocs ? "Não há pasta docs/." : `Já existe uma pasta docs/ sem a estrutura do padrão (${existentes} arquivo(s) Markdown).`}{" "}
              Posso criar <code>docs/</code> com as pastas <code>us/ uc/ reqs/ ac/ adr/</code>, os templates e o README do padrão.
              {existentes > 0 && " Nada do que já existe será alterado ou sobrescrito."}
            </p>
            <div>
              <Label className="mb-1">Idioma dos templates</Label>
              <select className="h-9 w-full rounded-md border border-input bg-transparent px-2 text-sm" value={idioma} onChange={(e) => setIdioma(e.target.value)}>
                <option value="pt-br">Português (pt-br)</option>
                <option value="en-us">English (en-us)</option>
              </select>
            </div>
            <label className="flex items-center gap-2">
              <input type="checkbox" checked={exemplo} onChange={(e) => setExemplo(e.target.checked)} />
              Incluir exemplo de referência (recuperação de senha)
            </label>
            <div className="flex justify-end gap-2">
              <Button variant="outline" onClick={onClose}>Cancelar</Button>
              <Button onClick={() => onConfirmar(idioma, exemplo)}>Criar estrutura</Button>
            </div>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
