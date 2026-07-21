use crate::axiom_context::AxiomContext;
use crate::gen::messages::{NodePath, PointInput};
use tree_sitter::Point;

#[path = "tsutil.rs"]
mod tsutil;

/// Resolve a point (0-based row + byte column, i.e. an editor cursor) to the
/// chain of syntax nodes that cover it, from the tree root down to the smallest
/// node at that point. This answers "what am I inside of here?" — the returned
/// `path` runs root-to-leaf, giving the full nesting context (e.g. module ->
/// ... -> expression_statement -> call_expression -> identifier), each with its
/// type, field name and span. `found` is false when the point lies outside the
/// source. An
/// unsupported language or oversized input returns a structured `error`.
pub fn node_at_point(ax: &dyn AxiomContext, input: PointInput) -> Result<NodePath, Box<dyn std::error::Error>> {
    let _ = ax;
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(NodePath { error: e, ..Default::default() }),
    };
    let lang = tsutil::canonical_language(&input.language);
    let pt = Point { row: input.row as usize, column: input.column as usize };
    let root = tree.root_node();

    let le = |a: Point, b: Point| a.row < b.row || (a.row == b.row && a.column <= b.column);
    let contains = |n: &tree_sitter::Node| le(n.start_position(), pt) && le(pt, n.end_position());

    if !contains(&root) {
        return Ok(NodePath { language: lang, found: false, path: Vec::new(), error: String::new() });
    }

    // Descend to the deepest node covering the point, recording field names.
    let mut cursor = tree.walk();
    let mut chain: Vec<(tree_sitter::Node, String)> = vec![(root, String::new())];
    while cursor.goto_first_child_for_point(pt).is_some() {
        let n = cursor.node();
        let f = cursor.field_name().unwrap_or("").to_string();
        chain.push((n, f));
    }
    // Trim any trailing node that does not actually contain the point (the
    // point can fall in a gap between children).
    while chain.len() > 1 && !contains(&chain.last().unwrap().0) {
        chain.pop();
    }

    let last = chain.len() - 1;
    let path = chain
        .iter()
        .enumerate()
        .map(|(i, (n, field))| {
            let mut sn = tsutil::to_syntax_node(n, i as u32, if i == 0 { -1 } else { (i - 1) as i32 }, field);
            if i < last {
                sn.children = vec![(i + 1) as u32];
            }
            sn
        })
        .collect();

    Ok(NodePath { language: lang, found: true, path, error: String::new() })
}
