import { useMemo, useState } from "react";
import { Combobox } from "@base-ui/react/combobox";
import { CheckIcon, ChevronDownIcon, XIcon } from "lucide-react";
import { cn } from "cn";

export type Opcao = { value: string; label: string };

const norm = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

type Base = {
  opcoes: Opcao[];
  /** Permite valores fora da lista (tags, stakeholders…). Em campos de referência fica desligado. */
  criavel?: boolean;
  placeholder?: string;
};

/** Mantém no menu só o que casa com a busca; com `criavel`, oferece também o texto digitado como novo valor. */
function useItens(opcoes: Opcao[], busca: string, criavel: boolean, selecionados: string[]) {
  return useMemo(() => {
    const q = norm(busca.trim());
    const lista = q ? opcoes.filter((o) => norm(o.label).includes(q) || norm(o.value).includes(q)) : opcoes;
    const bruto = busca.trim();
    const existe = opcoes.some((o) => o.value === bruto) || selecionados.includes(bruto);
    return criavel && bruto && !existe ? [...lista, { value: bruto, label: `Criar “${bruto}”` }] : lista;
  }, [opcoes, busca, criavel, selecionados]);
}

function Menu({ vazio }: { vazio: string }) {
  return (
    <Combobox.Portal>
      <Combobox.Positioner sideOffset={4} className="isolate z-[60]">
        <Combobox.Popup className="max-h-64 w-(--anchor-width) min-w-48 overflow-y-auto rounded-lg bg-popover p-1 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10">
          <Combobox.Empty className="px-2 py-1.5 text-xs text-muted-foreground empty:hidden">{vazio}</Combobox.Empty>
          <Combobox.List>
            {(o: Opcao) => (
              <Combobox.Item
                key={o.value}
                value={o.value}
                className="flex cursor-default items-center gap-2 rounded-md px-2 py-1.5 outline-none select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground"
              >
                <span className="flex-1 truncate">{o.label}</span>
                <Combobox.ItemIndicator><CheckIcon className="size-3.5" /></Combobox.ItemIndicator>
              </Combobox.Item>
            )}
          </Combobox.List>
        </Combobox.Popup>
      </Combobox.Positioner>
    </Combobox.Portal>
  );
}

const CAIXA =
  "flex min-h-8 w-full flex-wrap items-center gap-1 rounded-lg border border-input bg-transparent px-1.5 py-1 text-sm transition-colors focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 dark:bg-input/30";

/** Seleção múltipla com busca: chips para os valores escolhidos. */
export function ComboboxMultiplo({ valor, onChange, opcoes, criavel = false, placeholder }: Base & {
  valor: string[];
  onChange: (v: string[]) => void;
}) {
  const [busca, setBusca] = useState("");
  // valores já gravados que não estão na lista (ID de documento removido, tag antiga) continuam visíveis e removíveis
  const todas = useMemo(() => {
    const conhecidos = new Set(opcoes.map((o) => o.value));
    return [...opcoes, ...valor.filter((v) => !conhecidos.has(v)).map((v) => ({ value: v, label: v }))];
  }, [opcoes, valor]);
  const itens = useItens(todas, busca, criavel, valor);
  const rotulo = (v: string) => todas.find((o) => o.value === v)?.label ?? v;
  return (
    <Combobox.Root
      multiple
      items={itens}
      filter={null}
      value={valor}
      onValueChange={(v) => { onChange(v); setBusca(""); }}
      inputValue={busca}
      onInputValueChange={setBusca}
      itemToStringLabel={(v: string) => rotulo(v)}
    >
      <Combobox.Chips className={CAIXA}>
        {valor.map((v) => (
          <Combobox.Chip key={v} className="flex items-center gap-1 rounded-md bg-secondary px-1.5 py-0.5 text-xs text-secondary-foreground">
            <span className="max-w-48 truncate">{rotulo(v)}</span>
            <Combobox.ChipRemove aria-label="Remover" className="rounded-sm opacity-60 hover:opacity-100">
              <XIcon className="size-3" />
            </Combobox.ChipRemove>
          </Combobox.Chip>
        ))}
        <Combobox.Input
          placeholder={valor.length ? "" : placeholder ?? "Buscar…"}
          className="h-6 min-w-24 flex-1 bg-transparent px-1 outline-none placeholder:text-muted-foreground"
        />
      </Combobox.Chips>
      <Menu vazio={criavel ? "Digite para criar" : "Nenhum documento encontrado"} />
    </Combobox.Root>
  );
}

/** Seleção única com busca (e, opcionalmente, criação de valor novo). */
export function ComboboxUnico({ valor, onChange, opcoes, criavel = false, placeholder }: Base & {
  valor: string | undefined;
  onChange: (v: string | undefined) => void;
}) {
  const [busca, setBusca] = useState<string | null>(null); // null = não está filtrando
  const todas = useMemo(
    () => (valor && !opcoes.some((o) => o.value === valor) ? [...opcoes, { value: valor, label: valor }] : opcoes),
    [opcoes, valor],
  );
  const itens = useItens(todas, busca ?? "", criavel, valor ? [valor] : []);
  const rotulo = (v: string) => todas.find((o) => o.value === v)?.label ?? v;
  return (
    <Combobox.Root
      items={itens}
      filter={null}
      value={valor ?? null}
      onValueChange={(v: string | null) => { onChange(v ?? undefined); setBusca(null); }}
      onInputValueChange={(t, d) => setBusca(d.reason === "input-change" ? t : null)}
      itemToStringLabel={(v: string) => rotulo(v)}
    >
      <div className={cn(CAIXA, "flex-nowrap")}>
        <Combobox.Input placeholder={placeholder ?? "Buscar…"} className="h-6 min-w-0 flex-1 bg-transparent px-1 outline-none placeholder:text-muted-foreground" />
        {valor && (
          <Combobox.Clear aria-label="Limpar" className="rounded-sm p-0.5 opacity-60 hover:opacity-100">
            <XIcon className="size-3.5" />
          </Combobox.Clear>
        )}
        <Combobox.Trigger aria-label="Abrir" className="rounded-sm p-0.5 opacity-60 hover:opacity-100">
          <ChevronDownIcon className="size-3.5" />
        </Combobox.Trigger>
      </div>
      <Menu vazio={criavel ? "Digite para criar" : "Nenhum documento encontrado"} />
    </Combobox.Root>
  );
}
