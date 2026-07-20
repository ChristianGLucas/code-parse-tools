use crate::axiom_context::AxiomContext;
use crate::gen::messages::{SourceCode, SyntaxTree};

#[path = "tsutil.rs"]
mod tsutil;

/// Parse source code into a full concrete syntax tree using tree-sitter,
/// returned in flattened form: `nodes` is a flat array and each node references
/// its children by index (the root is `nodes[root]`, `parent = -1`). Every node
/// carries its grammar type, field name in its parent, named/error/missing
/// flags, and byte + row/column spans. Supports python, javascript, typescript,
/// tsx, go, rust, java, c, cpp, json and bash. Malformed source still parses
/// (with `has_error` set and ERROR/MISSING nodes present); an unsupported
/// language or oversized input returns a structured `error`.
pub fn parse(ax: &dyn AxiomContext, input: SourceCode) -> Result<SyntaxTree, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(SyntaxTree { error: e, ..Default::default() }),
    };
    let has_error = tree.root_node().has_error();
    let (nodes, truncated) = tsutil::build_flat_tree(&tree);
    Ok(SyntaxTree {
        language: tsutil::canonical_language(&input.language),
        node_count: nodes.len() as u32,
        root: 0,
        has_error,
        truncated,
        nodes,
        error: String::new(),
    })
}
