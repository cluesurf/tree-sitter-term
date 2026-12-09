# tree-sitter-term

Tree-sitter grammar for the [Term](https://term.surf) programming language (`.term` primary, `.tree` compatibility).

## Features

- Indentation-scoped blocks handled by a zero-UB C99 external scanner (`src/scanner.c`)
- Angle-bracket text literals (`<...>`) with `{expr}` and `{{expr}}` interpolation, nested `<...>` pairs, and escapes
- Raw single-line and multiline text literals (`<<...>>`)
- Slash paths (`/`, `@scope/pkg/path`, `./rel`, `grid/cells`, `/api/todos/:id`)
- Structural declarations (`deck`, `form`, `task`, `view`, `look`, `face`, `mask`, `wear`, `rule`, `test`, `hook`, `dock`, `tree`, `fuse`, `mine`, `mint`)
- Proof and contract clauses (`have`, `must`, `want`, `head`, `case`)
- Editor query files for highlighting, indentation, folding, locals, language injections, and symbol tags

## Supported Extensions

- `.term` (primary Term source and manifest extension)
- `.tree` (legacy compatibility and underlying Tree syntax)

## Queries

- `queries/highlights.scm` for syntax highlighting
- `queries/indents.scm` for indentation
- `queries/folds.scm` for code folding
- `queries/locals.scm` for scopes, definitions, and references
- `queries/injections.scm` for embedded host code and Markdown inside raw blocks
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

To highlight fenced `term` and `tree` blocks in Markdown, add the following to `after/queries/markdown/injections.scm`:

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

A starter Zed extension manifest is included in `zed/`:

- `zed/extension.toml` declares the `[grammars.term]` repository entry
- `zed/languages/term/config.toml` registers `.term` and `.tree` with 2-space indentation and `# ` line comments

To package the Zed extension, copy `queries/*.scm` into `zed/languages/term/` alongside `config.toml`.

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

Regenerate the parser and run the corpus test suite:

```sh
tree-sitter generate --no-bindings
tree-sitter test
```

## License

Apache-2.0
