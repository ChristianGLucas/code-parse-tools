#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::PointInput;
    use crate::node_at_point::node_at_point;
    use super::testctx::test_context;

    fn pi(text: &str, language: &str, row: u32, column: u32) -> PointInput {
        PointInput { text: text.to_string(), language: language.to_string(), row, column }
    }

    // Oracle by construction: in "def f(x):\n    return x + 1\n" the byte at
    // (row 1, col 11) is the `x` in `return x`. The path must run root(module)
    // down to that identifier, with consistent parent links.
    #[test]
    fn test_point_on_identifier() {
        let ax = test_context();
        let text = "def f(x):\n    return x + 1\n";
        let out = node_at_point(&ax, pi(text, "python", 1, 11)).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "python");
        assert!(out.found);
        assert!(out.path.len() >= 2);
        assert_eq!(out.path[0].node_type, "module");
        assert_eq!(out.path[0].parent, -1);
        let leaf = out.path.last().unwrap();
        assert_eq!(leaf.node_type, "identifier");
        // the leaf slices to "x"
        assert_eq!(&text.as_bytes()[leaf.start_byte as usize..leaf.end_byte as usize], b"x");
        // path is a chain: each element's parent is the previous index
        for (i, n) in out.path.iter().enumerate() {
            assert_eq!(n.parent, if i == 0 { -1 } else { (i - 1) as i32 });
        }
        // every node on the path actually covers the point (byte 21..22 region)
        for n in &out.path {
            assert!(n.start_byte <= 22 && 21 < n.end_byte, "{} does not cover point", n.node_type);
        }
    }

    // A point outside the source is reported as not found, not an error.
    #[test]
    fn test_point_out_of_range() {
        let ax = test_context();
        let out = node_at_point(&ax, pi("x = 1\n", "python", 99, 0)).unwrap();
        assert_eq!(out.error, "");
        assert!(!out.found);
        assert!(out.path.is_empty());
    }

    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = node_at_point(&ax, pi("x", "cobol", 0, 0)).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
        assert!(!out.found);
    }

    #[test]
    fn test_deterministic() {
        let ax = test_context();
        let text = "fn main() {\n    let y = 1;\n}\n";
        let a = node_at_point(&ax, pi(text, "rust", 1, 8)).unwrap();
        let b = node_at_point(&ax, pi(text, "rust", 1, 8)).unwrap();
        let ta: Vec<&str> = a.path.iter().map(|n| n.node_type.as_str()).collect();
        let tb: Vec<&str> = b.path.iter().map(|n| n.node_type.as_str()).collect();
        assert_eq!(ta, tb);
        assert!(a.found);
    }
}
