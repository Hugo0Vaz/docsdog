import { Menu } from "@base-ui/react/menu";
import { ChevronDownIcon, FolderOpenIcon } from "lucide-react";
import { Button } from "@/components/ui/button";

const ITEM = "flex cursor-default items-center rounded-md px-2 py-1.5 text-sm outline-none select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground";

/** Botão "Abrir…" com as duas formas de entrar num projeto. */
export function AbrirMenu({ rotulo = "Abrir…", variant = "outline", compacto = false, onExistente, onNovo }: {
  rotulo?: string;
  variant?: "outline" | "default";
  /** Só o ícone, para a barra lateral recolhida. */
  compacto?: boolean;
  onExistente: () => void;
  onNovo: () => void;
}) {
  return (
    <Menu.Root>
      <Menu.Trigger
        render={compacto
          ? <Button size="icon-sm" variant="ghost" title={rotulo} aria-label={rotulo} />
          : <Button size="sm" variant={variant} />}
      >
        {compacto ? <FolderOpenIcon /> : <>{rotulo} <ChevronDownIcon /></>}
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner sideOffset={4} side={compacto ? "right" : "bottom"} align="start" className="isolate z-[60]">
          <Menu.Popup className="min-w-52 rounded-lg bg-popover p-1 text-popover-foreground shadow-md ring-1 ring-foreground/10">
            <Menu.Item className={ITEM} onClick={onExistente}>Abrir projeto existente…</Menu.Item>
            <Menu.Item className={ITEM} onClick={onNovo}>Abrir novo projeto…</Menu.Item>
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}
