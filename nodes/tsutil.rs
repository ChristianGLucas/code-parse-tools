// Shared tree-sitter helpers for code-parse-tools nodes.
//
// The generated service.rs only wires the node files listed in axiom.yaml as
// crate modules, so shared code cannot live at the crate root. Each node that
// needs these helpers includes this file as its own submodule with
// `#[path = "tsutil.rs"] mod tsutil;` (the `#[path]` is resolved relative to
// nodes/). It is compiled once per including node; every function is pure.
#![allow(dead_code)]

use crate::gen::messages::{SyntaxErr, SyntaxNode};
use tree_sitter::{Language, Node, Parser, Tree};

/// Max accepted source length in bytes, checked on the RAW input before any
/// parse. tree-sitter parsing is roughly linear, but this bounds allocation and
/// the size of the flattened tree up front. (~2 MiB.)
pub const MAX_SOURCE_BYTES: usize = 2_000_000;
/// Max accepted tree-sitter query length in bytes.
pub const MAX_QUERY_BYTES: usize = 100_000;
/// Max number of nodes emitted into a flattened tree. Bounds output size; the
/// tree is marked truncated if this is hit. Chosen so the serialized message
/// stays well under the platform's 4 MiB gRPC message limit (~50 B/node).
pub const MAX_NODES: usize = 50_000;
/// Max number of query matches returned.
pub const MAX_MATCHES: usize = 10_000;
/// Max number of extracted symbols returned.
pub const MAX_SYMBOLS: usize = 20_000;
/// Max number of syntax-error regions collected by CheckSyntax.
pub const MAX_ERRORS: usize = 20_000;
/// Max bytes of source text copied into a single capture/result slice.
pub const MAX_SLICE_BYTES: usize = 4_096;
/// Soft cap on the total serialized text an output may carry (S-expression
/// string, sum of capture slices), keeping a single response under the
/// platform's 4 MiB gRPC message limit.
pub const MAX_OUTPUT_BYTES: usize = 3_000_000;
/// Hard cap on tree nesting depth for the S-expression renderer. tree-sitter's
/// native `to_sexp` is RECURSIVE and overflows the (small) service worker stack
/// on deeply-nested input — a whole-process crash. SExpression runs it on a
/// large-stack thread but still rejects beyond this depth so even that stack
/// cannot overflow. Verified safe: depth 50k renders on the stack below.
pub const MAX_SEXP_DEPTH: usize = 50_000;
/// Stack size for the thread that runs the recursive `to_sexp`. Large enough
/// that MAX_SEXP_DEPTH levels cannot overflow it.
pub const SEXP_STACK_BYTES: usize = 512 * 1024 * 1024;
/// Max distinct node types reported by Metrics.
pub const MAX_TYPE_COUNTS: usize = 50;

/// Resolve a language name (case-insensitive, trimmed) to a tree-sitter
/// Language. Returns the stable token "UNSUPPORTED_LANGUAGE" on an unknown name.
pub fn resolve_language(name: &str) -> Result<Language, String> {
    let key = name.trim().to_ascii_lowercase();
    let lang: Language = match key.as_str() {
        "python" | "py" => tree_sitter_python::LANGUAGE.into(),
        "javascript" | "js" => tree_sitter_javascript::LANGUAGE.into(),
        "typescript" | "ts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "go" | "golang" => tree_sitter_go::LANGUAGE.into(),
        "rust" | "rs" => tree_sitter_rust::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "c" => tree_sitter_c::LANGUAGE.into(),
        "cpp" | "c++" | "cxx" | "cc" => tree_sitter_cpp::LANGUAGE.into(),
        "json" => tree_sitter_json::LANGUAGE.into(),
        "bash" | "sh" | "shell" => tree_sitter_bash::LANGUAGE.into(),
        "" => return Err("MISSING_LANGUAGE".to_string()),
        _ => return Err("UNSUPPORTED_LANGUAGE".to_string()),
    };
    Ok(lang)
}

/// The canonical (lower-case) name a language input normalizes to, for echoing
/// back in the output. Falls back to the trimmed lower-case input.
pub fn canonical_language(name: &str) -> String {
    let key = name.trim().to_ascii_lowercase();
    match key.as_str() {
        "py" => "python",
        "js" => "javascript",
        "ts" => "typescript",
        "golang" => "go",
        "rs" => "rust",
        "c++" | "cxx" | "cc" => "cpp",
        "sh" | "shell" => "bash",
        other => other,
    }
    .to_string()
}

/// Enforce the raw-input size cap. Returns "INPUT_TOO_LARGE" if exceeded.
pub fn guard_source(text: &str) -> Result<(), String> {
    if text.len() > MAX_SOURCE_BYTES {
        return Err("INPUT_TOO_LARGE".to_string());
    }
    Ok(())
}

/// Validate size + language and parse the source into a tree-sitter Tree.
/// Errors are stable tokens (INPUT_TOO_LARGE / MISSING_LANGUAGE /
/// UNSUPPORTED_LANGUAGE / PARSE_FAILED) meant for the output `error` field.
pub fn parse_source(language: &str, text: &str) -> Result<Tree, String> {
    guard_source(text)?;
    let lang = resolve_language(language)?;
    let mut parser = Parser::new();
    parser
        .set_language(&lang)
        .map_err(|_| "PARSE_FAILED".to_string())?;
    parser.parse(text, None).ok_or_else(|| "PARSE_FAILED".to_string())
}

/// A UTF-8 safe, byte-bounded slice of `source` for a node span.
pub fn slice_text(source: &str, start: usize, end: usize) -> String {
    let end = end.min(source.len());
    if start >= end {
        return String::new();
    }
    let raw = &source.as_bytes()[start..end];
    if raw.len() <= MAX_SLICE_BYTES {
        // The span is on tree-sitter node boundaries, which are on UTF-8
        // boundaries, so this is valid UTF-8; be defensive anyway.
        String::from_utf8_lossy(raw).into_owned()
    } else {
        let mut cut = MAX_SLICE_BYTES;
        // step back to a char boundary
        while cut > 0 && !source.is_char_boundary(start + cut) {
            cut -= 1;
        }
        let mut s = String::from_utf8_lossy(&raw[..cut]).into_owned();
        s.push_str("...");
        s
    }
}

/// Convert a tree-sitter Node into a flat SyntaxNode with the given id/parent/
/// field_name. `children` is left empty for the caller to fill.
pub fn to_syntax_node(node: &Node, id: u32, parent: i32, field_name: &str) -> SyntaxNode {
    let sp = node.start_position();
    let ep = node.end_position();
    SyntaxNode {
        id,
        parent,
        node_type: node.kind().to_string(),
        field_name: field_name.to_string(),
        named: node.is_named(),
        is_error: node.is_error(),
        is_missing: node.is_missing(),
        start_byte: node.start_byte() as u32,
        end_byte: node.end_byte() as u32,
        start_row: sp.row as u32,
        start_column: sp.column as u32,
        end_row: ep.row as u32,
        end_column: ep.column as u32,
        children: Vec::new(),
    }
}

/// Build a flattened, index-referenced list of every node in the tree via an
/// iterative DFS (no recursion — safe on deeply nested input). Returns the flat
/// list and whether it was truncated at MAX_NODES. nodes[0] is the root.
pub fn build_flat_tree(tree: &Tree) -> (Vec<SyntaxNode>, bool) {
    let mut nodes: Vec<SyntaxNode> = Vec::new();
    let mut cursor = tree.walk();
    // parent_stack.last() is always the id of the current node's parent.
    let mut parent_stack: Vec<usize> = Vec::new();
    let mut truncated = false;

    loop {
        let node = cursor.node();
        let field = cursor.field_name().unwrap_or("");
        let id = nodes.len();
        let parent = parent_stack.last().map(|p| *p as i32).unwrap_or(-1);
        nodes.push(to_syntax_node(&node, id as u32, parent, field));
        if let Some(&p) = parent_stack.last() {
            nodes[p].children.push(id as u32);
        }
        if nodes.len() >= MAX_NODES {
            truncated = true;
            break;
        }

        if cursor.goto_first_child() {
            parent_stack.push(id);
            continue;
        }
        // No children: advance to a sibling, ascending as needed.
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return (nodes, truncated);
            }
            parent_stack.pop();
        }
    }
    (nodes, truncated)
}

/// Maximum nesting depth of the tree (root depth = 1), computed iteratively so
/// it is safe on arbitrarily deep input.
pub fn max_depth(tree: &Tree) -> usize {
    let mut cursor = tree.walk();
    let mut depth: usize = 1;
    let mut max: usize = 0;
    loop {
        if depth > max {
            max = depth;
        }
        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return max;
            }
            depth -= 1;
        }
    }
}

/// Collect every ERROR and MISSING node in the tree (iterative DFS).
pub fn collect_errors(tree: &Tree) -> Vec<SyntaxErr> {
    let mut out = Vec::new();
    let mut cursor = tree.walk();
    // Fast exit: a clean tree has no error anywhere.
    if !tree.root_node().has_error() {
        return out;
    }
    let mut recursed;
    loop {
        let node = cursor.node();
        if out.len() >= MAX_ERRORS {
            return out;
        }
        if node.is_error() || node.is_missing() {
            let sp = node.start_position();
            let ep = node.end_position();
            out.push(SyntaxErr {
                kind: if node.is_missing() { "MISSING" } else { "ERROR" }.to_string(),
                start_byte: node.start_byte() as u32,
                end_byte: node.end_byte() as u32,
                start_row: sp.row as u32,
                start_column: sp.column as u32,
                end_row: ep.row as u32,
                end_column: ep.column as u32,
            });
        }
        // DFS
        recursed = cursor.goto_first_child();
        if recursed {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return out;
            }
        }
    }
}

/// The symbol kind for a definition node type in a given language, or None if
/// the node type is not a definition we surface.
pub fn symbol_kind(language: &str, node_type: &str) -> Option<&'static str> {
    match language {
        "python" => match node_type {
            "function_definition" => Some("function"),
            "class_definition" => Some("class"),
            _ => None,
        },
        "javascript" => match node_type {
            "function_declaration" | "generator_function_declaration" => Some("function"),
            "class_declaration" => Some("class"),
            "method_definition" => Some("method"),
            _ => None,
        },
        "typescript" | "tsx" => match node_type {
            "function_declaration" | "generator_function_declaration" => Some("function"),
            "class_declaration" | "abstract_class_declaration" => Some("class"),
            "method_definition" | "method_signature" => Some("method"),
            "interface_declaration" => Some("interface"),
            "type_alias_declaration" => Some("type"),
            "enum_declaration" => Some("enum"),
            _ => None,
        },
        "go" => match node_type {
            "function_declaration" => Some("function"),
            "method_declaration" => Some("method"),
            "type_spec" => Some("type"),
            _ => None,
        },
        "rust" => match node_type {
            "function_item" => Some("function"),
            "struct_item" => Some("struct"),
            "enum_item" => Some("enum"),
            "trait_item" => Some("trait"),
            "mod_item" => Some("module"),
            "const_item" => Some("const"),
            "static_item" => Some("static"),
            "type_item" => Some("type"),
            "union_item" => Some("union"),
            "macro_definition" => Some("macro"),
            _ => None,
        },
        "java" => match node_type {
            "class_declaration" => Some("class"),
            "interface_declaration" => Some("interface"),
            "enum_declaration" => Some("enum"),
            "record_declaration" => Some("record"),
            "method_declaration" => Some("method"),
            "constructor_declaration" => Some("constructor"),
            _ => None,
        },
        "c" => match node_type {
            "function_definition" => Some("function"),
            "struct_specifier" => Some("struct"),
            "enum_specifier" => Some("enum"),
            "union_specifier" => Some("union"),
            _ => None,
        },
        "cpp" => match node_type {
            "function_definition" => Some("function"),
            "struct_specifier" => Some("struct"),
            "class_specifier" => Some("class"),
            "enum_specifier" => Some("enum"),
            "union_specifier" => Some("union"),
            "namespace_definition" => Some("namespace"),
            _ => None,
        },
        "bash" => match node_type {
            "function_definition" => Some("function"),
            _ => None,
        },
        _ => None,
    }
}

/// True if a function-like definition is enclosed by a type/class container for
/// this language, so it should be reported as a "method" rather than a bare
/// "function". Handles languages whose grammar has no distinct method node
/// (Python, C++, Rust impl/trait blocks); languages with a dedicated method
/// node (JS/TS/Go/Java) are already classified directly by `symbol_kind`.
pub fn is_method(node: &Node, language: &str) -> bool {
    let containers: &[&str] = match language {
        "python" => &["class_definition"],
        "rust" => &["impl_item", "trait_item"],
        "cpp" => &["class_specifier", "struct_specifier"],
        _ => return false,
    };
    let mut cur = node.parent();
    while let Some(n) = cur {
        if containers.contains(&n.kind()) {
            return true;
        }
        cur = n.parent();
    }
    false
}

/// Best-effort name of a definition node: prefer the "name" field, else a small
/// set of known name fields, else the first identifier-like descendant found in
/// a bounded search. Returns None if no name can be found.
pub fn definition_name(node: &Node, source: &str) -> Option<String> {
    if let Some(n) = node.child_by_field_name("name") {
        return Some(slice_text(source, n.start_byte(), n.end_byte()));
    }
    // C/C++ functions carry the name inside the declarator subtree.
    if let Some(decl) = node.child_by_field_name("declarator") {
        if let Some(name) = first_identifier(&decl, source, 64) {
            return Some(name);
        }
    }
    first_identifier(node, source, 64)
}

/// Find the first identifier-like named node within `budget` visited nodes
/// (bounded DFS so a pathological subtree cannot make this expensive).
fn first_identifier(node: &Node, source: &str, budget: usize) -> Option<String> {
    let mut cursor = node.walk();
    let mut visited = 0usize;
    loop {
        let n = cursor.node();
        visited += 1;
        if visited > budget {
            return None;
        }
        let k = n.kind();
        if n.is_named()
            && (k == "identifier"
                || k == "type_identifier"
                || k == "field_identifier"
                || k == "constant"
                || k.ends_with("_identifier"))
            && n.id() != node.id()
        {
            return Some(slice_text(source, n.start_byte(), n.end_byte()));
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() || cursor.node().id() == node.id() {
                return None;
            }
        }
    }
}
