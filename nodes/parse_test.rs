// Tests for the Parse node. Wired by the generated service as
// `#[cfg(test)] #[path="nodes/parse_test.rs"] mod parse_test;`.
#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::SourceCode;
    use crate::parse::parse;
    use super::testctx::test_context;

    fn src(text: &str, language: &str) -> SourceCode {
        SourceCode { text: text.to_string(), language: language.to_string() }
    }

    // Golden: a small python function parses to the expected shape, and the byte
    // spans are an INDEPENDENT oracle — the source slice at [start_byte,end_byte)
    // of the name node must equal the literal name we wrote ("f").
    #[test]
    fn test_python_golden_shape_and_span_oracle() {
        let ax = test_context();
        let text = "def f(x):\n    return x + 1\n";
        let out = parse(&ax, src(text, "python")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "python");
        assert!(!out.has_error);
        assert!(!out.truncated);
        assert_eq!(out.node_count, 16, "hand-counted node total for this input");
        assert_eq!(out.node_count as usize, out.nodes.len());

        let root = &out.nodes[out.root as usize];
        assert_eq!(root.node_type, "module");
        assert_eq!(root.parent, -1);

        // The identifier held in the function's `name` field must slice to "f".
        let name_node = out
            .nodes
            .iter()
            .find(|n| n.node_type == "identifier" && n.field_name == "name")
            .expect("a name identifier");
        let slice = &text.as_bytes()[name_node.start_byte as usize..name_node.end_byte as usize];
        assert_eq!(std::str::from_utf8(slice).unwrap(), "f");

        assert!(out.nodes.iter().any(|n| n.node_type == "function_definition"));
    }

    // Structural invariants that hold for ANY valid flat tree — a from-scratch
    // consistency oracle independent of tree-sitter's internals.
    #[test]
    fn test_flat_tree_invariants() {
        let ax = test_context();
        let text = "def outer():\n    def inner(a, b):\n        return a * b\n    return inner\n";
        let out = parse(&ax, src(text, "python")).unwrap();
        assert_eq!(out.error, "");
        for n in &out.nodes {
            // spans are ordered and in bounds
            assert!(n.start_byte <= n.end_byte);
            assert!(n.end_byte as usize <= text.len());
            // parent/child links are mutually consistent
            if n.parent >= 0 {
                let p = &out.nodes[n.parent as usize];
                assert!(p.children.contains(&n.id), "parent must list child {}", n.id);
                // child span is contained in parent span
                assert!(p.start_byte <= n.start_byte && n.end_byte <= p.end_byte);
            } else {
                assert_eq!(n.id, out.root);
            }
            for &c in &n.children {
                assert_eq!(out.nodes[c as usize].parent, n.id as i32);
            }
        }
    }

    // Cross-language: the same tool parses Rust and reports Rust node types.
    #[test]
    fn test_rust_cross_language() {
        let ax = test_context();
        let out = parse(&ax, src("fn main() {}\nstruct S;\n", "rust")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "rust");
        assert!(out.nodes.iter().any(|n| n.node_type == "function_item"));
        assert!(out.nodes.iter().any(|n| n.node_type == "struct_item"));
    }

    // Malformed source is NOT an error — it parses with has_error set.
    #[test]
    fn test_invalid_source_sets_has_error_not_error() {
        let ax = test_context();
        let out = parse(&ax, src("def f(", "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(out.has_error);
    }

    // An unsupported language is a structured error with an empty tree.
    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = parse(&ax, src("SELECT 1", "cobol")).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
        assert_eq!(out.node_count, 0);
        assert!(out.nodes.is_empty());
    }

    // Oversized input is refused before parsing.
    #[test]
    fn test_input_too_large() {
        let ax = test_context();
        let big = "x = 1\n".repeat(400_000); // ~2.4 MB > 2 MB cap
        let out = parse(&ax, src(&big, "python")).unwrap();
        assert_eq!(out.error, "INPUT_TOO_LARGE");
    }

    // A very large (but valid, under the input cap) file is capped at the node
    // limit and flagged truncated, keeping the serialized output bounded rather
    // than exceeding the platform's message-size limit.
    #[test]
    fn test_large_file_is_truncated_not_unbounded() {
        let ax = test_context();
        // ~10k functions -> ~150k nodes, well over the 50k node cap.
        let text: String = (0..10_000).map(|i| format!("def f{i}(): return {i}\n")).collect();
        let out = parse(&ax, src(&text, "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(out.truncated, "a huge file must be truncated");
        assert!(out.node_count <= 50_000, "node_count {} exceeds cap", out.node_count);
        assert_eq!(out.node_count as usize, out.nodes.len());
        // The truncated tree is still internally consistent (no dangling indices).
        for n in &out.nodes {
            if n.parent >= 0 {
                assert!((n.parent as usize) < out.nodes.len());
            }
            for &c in &n.children {
                assert!((c as usize) < out.nodes.len());
            }
        }
    }

    // Determinism: identical input yields an identical tree.
    #[test]
    fn test_deterministic() {
        let ax = test_context();
        let text = "class C:\n    def m(self):\n        return 42\n";
        let a = parse(&ax, src(text, "python")).unwrap();
        let b = parse(&ax, src(text, "python")).unwrap();
        assert_eq!(a.node_count, b.node_count);
        let types_a: Vec<&str> = a.nodes.iter().map(|n| n.node_type.as_str()).collect();
        let types_b: Vec<&str> = b.nodes.iter().map(|n| n.node_type.as_str()).collect();
        assert_eq!(types_a, types_b);
    }
}
