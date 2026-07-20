use crate::axiom_context::AxiomContext;
use crate::gen::messages::{SourceCode, SyntaxCheck};

#[path = "tsutil.rs"]
mod tsutil;

/// Check whether source code is syntactically valid for its language and locate
/// every syntax error. `ok` is true only when tree-sitter finds no ERROR or
/// MISSING nodes; otherwise `errors` lists each problem region (kind ERROR or
/// MISSING) with byte + row/column spans. Note the distinction: invalid source
/// is a SUCCESSFUL check (`ok=false`, populated `errors`, empty `error`),
/// whereas an unsupported language or oversized input sets the top-level
/// structured `error` instead.
pub fn check_syntax(ax: &dyn AxiomContext, input: SourceCode) -> Result<SyntaxCheck, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(SyntaxCheck { error: e, ..Default::default() }),
    };
    let errors = tsutil::collect_errors(&tree);
    Ok(SyntaxCheck {
        language: tsutil::canonical_language(&input.language),
        ok: errors.is_empty(),
        error_count: errors.len() as u32,
        errors,
        error: String::new(),
    })
}
