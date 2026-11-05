# AGENTS.md — usando o padrao DocsDog

Instrucoes para agentes de IA que vao escrever ou manter a documentacao `docs/`
deste projeto com a CLI `docsdog`.

1. **Ordem de trabalho**: UH -> (UC) -> REQ -> AC -> `docsdog check` -> `docsdog trace`.
   Nao pule etapas: todo REQ precisa de uma UH ou UC de origem, todo AC precisa
   de um REQ que ele verifica.
2. **Sempre crie artefatos com `docsdog new <tipo> "titulo" [opcoes]`**, nunca
   numere ou nomeie arquivos a mao. `docsdog new` calcula o ID, o slug, e
   valida as referencias antes de gravar.
3. **Nunca edite `docs/TRACE.md` a mao** — ele e gerado por `docsdog trace` e
   sera sobrescrito. Nunca reutilize nem renumere IDs, mesmo de artefatos
   `rejeitado`/`obsoleto` (eles permanecem no repositorio).
4. **Ao alterar o conteudo de um artefato existente**, incremente `versao` e
   rode `docsdog impacto <ID>` para revisar o que pode ter sido afetado
   (REQs derivados, RNF que restringem, ACs, uma ADR relacionada).
5. **Ao implementar codigo a partir de um REQ/AC**: cite `REQ-xxxx`/`AC-xxxx`
   na mensagem de commit, nomeie testes como `test_AC_xxxx_*`, e preencha
   `teste_ref` no AC correspondente depois que o teste existir.
6. **Um requisito por arquivo.** RNF sempre precisa de `metrica` com `alvo`
   mensuravel, e de `restringe` preenchido (escopo local) ou `escopo: global`.
7. **Decisoes de arquitetura (ADR)**: se uma decisao afeta um UH/UC/REQ/AC,
   adicione o ID da ADR no campo `decisoes` desse artefato — nao crie um
   campo equivalente na propria ADR.
8. **Antes de abrir um PR**, rode `docsdog check --estrito`, `docsdog lint` e
   `docsdog trace --verificar`; corrija o que aparecer antes de pedir review.
9. **Idioma**: o conteudo de um artefato (titulo, prosa, secoes) segue o
   idioma escolhido no `docsdog init --lang` do projeto (pt-br ou en-us), mas
   as **chaves do front matter e os valores de enum** (`status`, `tipo`,
   `categoria`, etc.) sao sempre os tokens em portugues definidos pelo
   schema — nunca traduza uma chave ou um valor de enum.
