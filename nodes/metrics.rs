use crate::axiom_context::AxiomContext;
use crate::gen::messages::{CodeMetrics, SourceCode, TypeCount};
use std::collections::HashMap;

#[path = "tsutil.rs"]
mod tsutil;

/// Compute structural metrics of source code from its tree-sitter tree: total
/// node count, named-node count, error+missing count, maximum nesting depth, and
/// the most frequent node types (top 50, sorted by count then name). A compact,
/// language-agnostic structural fingerprint useful for complexity signals and
/// codebase analytics. An unsupported language or oversized input returns a
/// structured `error`.
pub fn metrics(ax: &dyn AxiomContext, input: SourceCode) -> Result<CodeMetrics, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(CodeMetrics { error: e, ..Default::default() }),
    };

    let mut node_count: u32 = 0;
    let mut named_count: u32 = 0;
    let mut error_count: u32 = 0;
    let mut max_depth: u32 = 0;
    let mut type_counts: HashMap<String, u32> = HashMap::new();

    // Iterative DFS tracking depth (root depth = 1).
    let mut cursor = tree.walk();
    let mut depth: u32 = 1;
    'walk: loop {
        let node = cursor.node();
        node_count += 1;
        if node.is_named() {
            named_count += 1;
        }
        if node.is_error() || node.is_missing() {
            error_count += 1;
        }
        if depth > max_depth {
            max_depth = depth;
        }
        *type_counts.entry(node.kind().to_string()).or_insert(0) += 1;

        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                break 'walk;
            }
            depth -= 1;
        }
    }

    // Top-N node types, sorted by count desc then name asc for determinism.
    let mut counts: Vec<TypeCount> = type_counts
        .into_iter()
        .map(|(node_type, count)| TypeCount { node_type, count })
        .collect();
    counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.node_type.cmp(&b.node_type)));
    counts.truncate(tsutil::MAX_TYPE_COUNTS);

    Ok(CodeMetrics {
        language: tsutil::canonical_language(&input.language),
        node_count,
        named_count,
        error_count,
        max_depth,
        type_counts: counts,
        error: String::new(),
    })
}
