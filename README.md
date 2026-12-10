# tree-sitter-term

Tree-sitter grammar for the [Term](https://term.surf) programming language (`.term` primary, `.tree` compatibility).

## Features

- Indentation-scoped blocks handled by a zero-UB C99 external scanner (`src/scanner.c`)
- Single-quoted text literals (`'...'`) with `{expr}` interpolation and backslash escapes (`\'`, `\\`, `\n`, `\{`, `\u(...)`, `\x(...)`)
- Indented multiline `text` and `role text` blocks with `{expr}` interpolation and inline `text(...)` balanced-paren scopes
- Embedded host language blocks (`role rust`, `role typescript`, `role sql`, `role css`, `role html`, `role markdown`, `role python`, `role shell`, `role code(...)`) with Tree-sitter language injections
- Built-in grammar scopes (`math`, `query`, `pattern`, `glob`, `schedule`, and `$...$` inline math shorthand)
- Dot member access (`grid.cells.length`, `user.name`, `matrix.0.1`, `table.{key}`, `a.b(x).c(y)`, `user.name?`, `make statement.dock`)
- Slash paths for imports, routes, and globs (`/`, `./rel`, `../parent`, `@scope/pkg/path`, `/api/todos/:id`, `@/book/**/(code|view)/**/*.term`, `**/*.term`)
- Structural declarations (`deck`, `form`, `task`, `view`, `look`, `face`, `mask`, `suit`, `band`, `wear`, `rule`, `fact`, `test`, `hook`, `dock`, `bear`, `load`, `tree`, `fuse`, `mine`, `mint`, `sandbox`, `allow`)
- Control flow, contracts, and proofs (`fork`, `hold`, `miss`, `sift`, `case`, `walk`, `back`, `halt`, `wait`, `have`, `must`, `want`, `head`, `mark`)
- Six editor query files for highlighting, indentation, folding, locals, language injections, and symbol tags

## Supported Extensions

- `.term` (primary Term source and manifest extension)
- `.tree` (legacy compatibility and underlying Tree syntax)

## Queries

- `queries/highlights.scm` for syntax highlighting
- `queries/indents.scm` for indentation
- `queries/folds.scm` for code folding
- `queries/locals.scm` for scopes, definitions, and references
- `queries/injections.scm` for embedded `role <lang>` blocks and built-in grammar scopes (`query`, `math`, `pattern`)
- `queries/tags.scm` for symbol definitions and call references

## Editor Setup

### Neovim (`nvim-treesitter`)

Register the parser in your Neovim configuration:

```lua
local parser_config = require("nvim-treesitter.parsers").get_parser_configs()
parser_config.term = {
  install_info = {
    url = "https://github.com/cluesurf/tree-sitter-term",
    files = { "src/parser.c", "src/scanner.c" },
    branch = "make",
  },
  filetype = "term",
}
vim.filetype.add({ extension = { term = "term", tree = "term" } })
```

Copy or symlink `queries/*.scm` into your Neovim `queries/term/` runtime directory.

To highlight fenced `term` and `tree` blocks in Markdown, add this query to `after/queries/markdown/injections.scm`:

```scheme
(fenced_code_block
  (info_string
    (language) @_lang)
  (code_fence_content) @injection.content
  (#match? @_lang "^(term|tree)$")
  (#set! injection.language "term"))
```

### Helix

Add the language and grammar entries to `$XDG_CONFIG_HOME/helix/languages.toml`:

```toml
[[language]]
name = "term"
scope = "source.term"
injection-regex = "^(term|tree)$"
file-types = ["term", "tree"]
comment-token = "#"
indent = { tab-width = 2, unit = "  " }
roots = ["deck.term", "deck.tree"]

[[grammar]]
name = "term"
source = { git = "https://github.com/cluesurf/tree-sitter-term", rev = "make" }
```

Copy `queries/*.scm` into `$XDG_CONFIG_HOME/helix/runtime/queries/term/`, then run:

```sh
hx --grammar fetch && hx --grammar build
```

### Zed

A Zed extension manifest and synced language configuration live in `zed/`:

- `zed/extension.toml` declares the `[grammars.term]` repository entry
- `zed/languages/term/config.toml` registers `.term` and `.tree` with 2-space indentation, kebab-case word characters, and `# ` line comments
- `zed/languages/term/*.scm` mirrors `queries/*.scm` for highlighting, indentation, folding, locals, injections, and symbol tags

### GitHub Linguist

This repository declares scope `source.term`, extensions `["term", "tree"]`, injection regex `^(term|tree)$`, and all six query files (`highlights.scm`, `indents.scm`, `folds.scm`, `locals.scm`, `injections.scm`, `tags.scm`) in both `tree-sitter.json` and `package.json`.

## Rust Crate

Add `tree-sitter-term` to `Cargo.toml`:

```rust
let mut parser = tree_sitter::Parser::new();
parser
    .set_language(&tree_sitter_term::LANGUAGE.into())
    .expect("Error loading Term parser");
```

The crate exports `LANGUAGE`, `NODE_TYPES`, `HIGHLIGHTS_QUERY`, `INDENTS_QUERY`, `LOCALS_QUERY`, `FOLDS_QUERY`, `INJECTIONS_QUERY`, and `TAGS_QUERY`.

## Development

Regenerate the parser, run the corpus suite, and verify the Rust bindings:

```sh
tree-sitter generate --no-bindings
tree-sitter test
cargo test
```

## License

Apache-2.0
