import {
  MDXEditor, headingsPlugin, listsPlugin, quotePlugin, thematicBreakPlugin, markdownShortcutPlugin,
  tablePlugin, linkPlugin, codeBlockPlugin, diffSourcePlugin, toolbarPlugin, UndoRedo, BoldItalicUnderlineToggles,
  BlockTypeSelect, ListsToggle, InsertTable, DiffSourceToggleWrapper,
} from "@mdxeditor/editor";

/** Editor Markdown do corpo. `chave` (ID do artefato) força remontagem ao trocar de documento. */
export function CorpoEditor({ chave, valor, onChange }: { chave: string; valor: string; onChange: (md: string) => void }) {
  return (
    <MDXEditor
      key={chave}
      markdown={valor}
      onChange={onChange}
      contentEditableClassName="prose prose-sm max-w-none min-h-64 dark:prose-invert"
      plugins={[
        headingsPlugin(), listsPlugin(), quotePlugin(), thematicBreakPlugin(), linkPlugin(), tablePlugin(),
        codeBlockPlugin({ defaultCodeBlockLanguage: "" }),
        markdownShortcutPlugin(),
        diffSourcePlugin({ viewMode: "rich-text" }),
        toolbarPlugin({
          toolbarContents: () => (
            <DiffSourceToggleWrapper>
              <UndoRedo /> <BoldItalicUnderlineToggles /> <BlockTypeSelect /> <ListsToggle /> <InsertTable />
            </DiffSourceToggleWrapper>
          ),
        }),
      ]}
    />
  );
}
