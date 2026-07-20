use crate::axiom_context::AxiomContext;
use crate::gen::messages::{SourceCode, Symbol, SymbolList};

#[path = "tsutil.rs"]
mod tsutil;

/// Extract the definitions declared in source code — functions, methods,
/// classes, structs, interfaces, enums, traits, and more — each with its kind,
/// name, and byte + line span. Definitions are found by walking the tree-sitter
/// tree (including nested ones, e.g. methods inside classes) using a
/// per-language map of definition node types, so it works uniformly across
/// python, javascript, typescript, tsx, go, rust, java, c, cpp and bash. JSON
/// has no definitions and returns an empty list. Symbols are returned in source
/// order; an unsupported language or oversized input returns a structured
/// `error`.
pub fn extract_symbols(ax: &dyn AxiomContext, input: SourceCode) -> Result<SymbolList, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(SymbolList { error: e, ..Default::default() }),
    };
    let lang = tsutil::canonical_language(&input.language);
    let mut symbols: Vec<Symbol> = Vec::new();
    let mut truncated = false;

    // Iterative DFS over every node; a node whose type maps to a symbol kind
    // becomes a Symbol (with a best-effort name).
    let mut cursor = tree.walk();
    'walk: loop {
        let node = cursor.node();
        if let Some(kind) = tsutil::symbol_kind(&lang, node.kind()) {
            if let Some(name) = tsutil::definition_name(&node, &input.text) {
                if symbols.len() >= tsutil::MAX_SYMBOLS {
                    truncated = true;
                    break;
                }
                let kind = if kind == "function" && tsutil::is_method(&node, &lang) {
                    "method"
                } else {
                    kind
                };
                let sp = node.start_position();
                let ep = node.end_position();
                symbols.push(Symbol {
                    kind: kind.to_string(),
                    name,
                    start_byte: node.start_byte() as u32,
                    end_byte: node.end_byte() as u32,
                    start_row: sp.row as u32,
                    end_row: ep.row as u32,
                });
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }

    Ok(SymbolList {
        language: lang,
        count: symbols.len() as u32,
        truncated,
        symbols,
        error: String::new(),
    })
}
