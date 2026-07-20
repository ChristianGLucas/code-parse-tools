#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::SourceCode;
    use crate::metrics::metrics;
    use super::testctx::test_context;

    fn src(text: &str, language: &str) -> SourceCode {
        SourceCode { text: text.to_string(), language: language.to_string() }
    }

    // Oracle by construction: for "def f(x):\n    return x + 1\n" the tree has
    // exactly 16 nodes and a maximum nesting depth of 6
    // (module > function_definition > block > return_statement > binary_operator
    // > identifier), both hand-derived from the grammar.
    #[test]
    fn test_python_metrics_oracle() {
        let ax = test_context();
        let out = metrics(&ax, src("def f(x):\n    return x + 1\n", "python")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "python");
        assert_eq!(out.node_count, 16);
        assert_eq!(out.max_depth, 6);
        assert_eq!(out.error_count, 0);
        assert!(out.named_count > 0 && out.named_count < out.node_count);
        // type_counts are sorted by count desc then name asc, and reference real
        // node types from this input.
        assert!(!out.type_counts.is_empty());
        for w in out.type_counts.windows(2) {
            assert!(
                w[0].count > w[1].count || (w[0].count == w[1].count && w[0].node_type <= w[1].node_type),
                "type_counts not sorted: {:?} then {:?}",
                w[0],
                w[1]
            );
        }
        assert!(out.type_counts.iter().any(|t| t.node_type == "identifier"));
    }

    // Errors are counted for invalid source.
    #[test]
    fn test_error_count_on_invalid() {
        let ax = test_context();
        let out = metrics(&ax, src("def f(\n", "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(out.error_count >= 1);
    }

    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = metrics(&ax, src("x", "cobol")).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
        assert_eq!(out.node_count, 0);
    }

    #[test]
    fn test_deterministic() {
        let ax = test_context();
        let text = "fn main() {\n    for i in 0..10 { println!(\"{}\", i); }\n}\n";
        let a = metrics(&ax, src(text, "rust")).unwrap();
        let b = metrics(&ax, src(text, "rust")).unwrap();
        assert_eq!(a.node_count, b.node_count);
        assert_eq!(a.max_depth, b.max_depth);
        assert_eq!(a.type_counts.len(), b.type_counts.len());
    }
}
