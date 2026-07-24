#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::SourceCode;
    use crate::s_expression::s_expression;
    use super::testctx::test_context;

    fn src(text: &str, language: &str) -> SourceCode {
        SourceCode { text: text.to_string(), language: language.to_string() }
    }

    // Golden with an INDEPENDENT oracle: the exact S-expression a person derives
    // from the Python grammar for this tiny input, compared byte-for-byte.
    #[test]
    fn test_python_exact_sexp() {
        let ax = test_context();
        let out = s_expression(&ax, src("def f(): pass\n", "python")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "python");
        assert!(!out.has_error);
        assert_eq!(
            out.sexp,
            "(module (function_definition name: (identifier) parameters: (parameters) body: (block (pass_statement))))"
        );
    }

    #[test]
    fn test_json_exact_sexp() {
        let ax = test_context();
        let out = s_expression(&ax, src("[1, 2, 3]", "json")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.sexp, "(document (array (number) (number) (number)))");
        assert!(!out.has_error);
    }

    #[test]
    fn test_invalid_sets_has_error() {
        let ax = test_context();
        let out = s_expression(&ax, src("def f(", "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(out.has_error);
        assert!(out.sexp.contains("ERROR") || out.sexp.contains("MISSING"));
    }

    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = s_expression(&ax, src("x", "brainfuck")).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
        assert_eq!(out.sexp, "");
    }

    #[test]
    fn test_deterministic() {
        let ax = test_context();
        let a = s_expression(&ax, src("fn main() {}", "rust")).unwrap();
        let b = s_expression(&ax, src("fn main() {}", "rust")).unwrap();
        assert_eq!(a.sexp, b.sexp);
    }

    // A huge file renders its full S-expression without crashing or being
    // truncated — response size is the platform's concern, not this node's.
    #[test]
    fn test_large_sexp_is_not_truncated() {
        let ax = test_context();
        let text: String = (0..60_000).map(|i| format!("def f{i}(): return {i}\n")).collect();
        let out = s_expression(&ax, src(&text, "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(!out.truncated, "node code never truncates output");
        assert!(out.sexp.len() > 3_000_000, "expected a sexp well over the old output cap, got {}", out.sexp.len());
        assert!(!out.sexp.ends_with("...(truncated)"));
    }

    // Deeply-nested source (~8000 levels, ~16 KB) would overflow the service
    // worker's small stack via the recursive native to_sexp and crash the whole
    // process. The node must render it safely on its large-stack thread instead
    // — no crash, a real result.
    #[test]
    fn test_deep_nesting_does_not_crash() {
        let ax = test_context();
        let depth = 8_000;
        let text = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
        let out = s_expression(&ax, src(&text, "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(!out.has_error);
        assert!(out.sexp.contains("parenthesized_expression"));
    }

    // Pathologically deep nesting beyond the safe cap is rejected with a
    // structured error, never a crash.
    #[test]
    fn test_excessive_depth_is_rejected() {
        let ax = test_context();
        let depth = 60_000; // > MAX_SEXP_DEPTH (50_000)
        let text = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
        let out = s_expression(&ax, src(&text, "python")).unwrap();
        assert_eq!(out.error, "INPUT_TOO_DEEP");
        assert_eq!(out.sexp, "");
    }
}
