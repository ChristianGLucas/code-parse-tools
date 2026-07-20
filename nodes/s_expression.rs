use crate::axiom_context::AxiomContext;
use crate::gen::messages::{SExpr, SourceCode};

#[path = "tsutil.rs"]
mod tsutil;

/// Render source code as a tree-sitter S-expression — the compact, LISP-style
/// text form of the whole syntax tree, e.g.
/// "(module (function_definition name: (identifier) body: (block ...)))". This
/// is the most human- and LLM-readable summary of a file's structure. Supports
/// the same languages as Parse. `has_error` is set when the tree contains
/// ERROR/MISSING nodes; an unsupported language or oversized input returns a
/// structured `error`.
pub fn s_expression(ax: &dyn AxiomContext, input: SourceCode) -> Result<SExpr, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(SExpr { error: e, ..Default::default() }),
    };
    let root = tree.root_node();
    Ok(SExpr {
        language: tsutil::canonical_language(&input.language),
        sexp: root.to_sexp(),
        has_error: root.has_error(),
        error: String::new(),
    })
}
