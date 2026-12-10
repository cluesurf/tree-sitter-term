//! This crate provides Term (`.term` and `.tree`) language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [`LANGUAGE`] constant to add this language to a
//! tree-sitter [`Parser`][], and then use the parser to parse some code:
//!
//! ```
//! let code = r#"
//! task greet
//!   take user, like profile
//!   like text
//!   back 'Hello, {user.name}'
//! "#;
//! let mut parser = tree_sitter::Parser::new();
//! let language = tree_sitter_term::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading Term parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [`Parser`]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_term() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for Term (`.term` and `.tree`).
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_term) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// The syntax highlighting query for Term (`.term` and `.tree`).
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

/// The indentation query for Term (`.term` and `.tree`).
pub const INDENTS_QUERY: &str = include_str!("../../queries/indents.scm");

/// The locals query for Term (`.term` and `.tree`).
pub const LOCALS_QUERY: &str = include_str!("../../queries/locals.scm");

/// The folding query for Term (`.term` and `.tree`).
pub const FOLDS_QUERY: &str = include_str!("../../queries/folds.scm");

/// The language injection query for Term (`.term` and `.tree`).
pub const INJECTIONS_QUERY: &str = include_str!("../../queries/injections.scm");

/// The symbol tags query for Term (`.term` and `.tree`).
pub const TAGS_QUERY: &str = include_str!("../../queries/tags.scm");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&LANGUAGE.into())
            .expect("Error loading Term parser");
    }

    #[test]
    fn test_parses_modern_term_constructs() {
        let source = r#"
load @term/base/list
  find length
bear ./sub

sandbox network
  allow host, 'api.example.com'

band numeric
  mark shared

suit coach
  wear scorer
    task score
      take self
      like number
      back self.years

task demo
  take user, like profile
  like text
  save n, grid.cells.length
  save cell, matrix.0.1
  save entry, table.{key}
  save chained, a.b(x).c(y)
  save maybe-name, user.name?
  save stmt, make statement.dock
  save sq, $x^2 + 1$
  save q, query(select * from users where id = {{user-id}})
  save p, pattern([0-9]{2,4})
  save g, glob(**/*.(ts|js))
  save s, schedule(0 9 * * 1-5)
  save prose
    text
      Hello {user.name}
      Line two
  save embedded
    role rust
      fn add(a: i64, b: i64) -> i64 { a + b }
  fork test, is-above n, 0
    hold
      wait fs.read-file(./data/config.json)
      back 'ok: {user.name}'
    miss
      halt 'empty'

dock /api/todos/:id
  task get
    back json-response(200)

fact zero-is-even
  must is-equal modulo(0, 2), 0
"#;
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&LANGUAGE.into())
            .expect("Error loading Term parser");
        let tree = parser.parse(source, None).expect("parse returned None");
        assert!(
            !tree.root_node().has_error(),
            "unexpected parse error: {}",
            tree.root_node().to_sexp()
        );
    }

    #[test]
    fn test_all_queries_compile() {
        let language: tree_sitter::Language = LANGUAGE.into();
        for (name, query_src) in [
            ("highlights", HIGHLIGHTS_QUERY),
            ("indents", INDENTS_QUERY),
            ("locals", LOCALS_QUERY),
            ("folds", FOLDS_QUERY),
            ("injections", INJECTIONS_QUERY),
            ("tags", TAGS_QUERY),
        ] {
            tree_sitter::Query::new(&language, query_src)
                .unwrap_or_else(|err| panic!("query `{name}` failed to compile: {err}"));
        }
    }
}
