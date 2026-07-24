use crate::axiom_context::AxiomContext;
use crate::gen::messages::{SExpr, SourceCode};

#[path = "tsutil.rs"]
mod tsutil;

/// Render source code as a tree-sitter S-expression — the compact, LISP-style
/// text form of the whole syntax tree, e.g.
/// "(module (function_definition name: (identifier) body: (block ...)))". This
/// is the most human- and LLM-readable summary of a file's structure. Supports
/// the same languages as Parse. `has_error` is set when the tree contains
/// ERROR/MISSING nodes. An unsupported language, or a tree nested beyond the
/// safe depth, returns a structured `error` (UNSUPPORTED_LANGUAGE /
/// INPUT_TOO_DEEP).
pub fn s_expression(ax: &dyn AxiomContext, input: SourceCode) -> Result<SExpr, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(SExpr { error: e, ..Default::default() }),
    };
    let language = tsutil::canonical_language(&input.language);
    let has_error = tree.root_node().has_error();

    // tree-sitter's native `to_sexp` recurses one stack frame per tree level and
    // will overflow the service worker's small stack — crashing the whole shared
    // process — on deeply-nested input. Reject beyond a hard depth, then run the
    // recursion on a large-stack thread so ordinary-but-deep input is safe.
    if tsutil::max_depth(&tree) > tsutil::MAX_SEXP_DEPTH {
        return Ok(SExpr { language, has_error, error: "INPUT_TOO_DEEP".to_string(), ..Default::default() });
    }
    let sexp_result = std::thread::Builder::new()
        .stack_size(tsutil::SEXP_STACK_BYTES)
        .spawn(move || tree.root_node().to_sexp())
        .ok()
        .and_then(|h| h.join().ok());
    let sexp = match sexp_result {
        Some(s) => s,
        None => return Ok(SExpr { language, has_error, error: "SEXP_FAILED".to_string(), ..Default::default() }),
    };

    Ok(SExpr { language, sexp, has_error, truncated: false, error: String::new() })
}
