#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::SourceCode;
    use crate::check_syntax::check_syntax;
    use super::testctx::test_context;

    fn src(text: &str, language: &str) -> SourceCode {
        SourceCode { text: text.to_string(), language: language.to_string() }
    }

    // Valid source: ok, no errors, empty top-level error.
    #[test]
    fn test_valid_source() {
        let ax = test_context();
        let out = check_syntax(&ax, src("def f(x):\n    return x + 1\n", "python")).unwrap();
        assert_eq!(out.error, "");
        assert!(out.ok);
        assert_eq!(out.error_count, 0);
        assert!(out.errors.is_empty());
    }

    // Invalid source: a SUCCESSFUL check that reports the error region, with the
    // top-level `error` still empty (the key contract distinction).
    #[test]
    fn test_invalid_source_reports_errors_not_top_level_error() {
        let ax = test_context();
        let out = check_syntax(&ax, src("def f(\n", "python")).unwrap();
        assert_eq!(out.error, "", "invalid source is a successful check, not a tool error");
        assert!(!out.ok);
        assert!(out.error_count >= 1);
        assert_eq!(out.error_count as usize, out.errors.len());
        assert!(out.errors.iter().all(|e| e.kind == "ERROR" || e.kind == "MISSING"));
    }

    // A valid Rust program checks clean.
    #[test]
    fn test_valid_rust() {
        let ax = test_context();
        let out = check_syntax(&ax, src("fn main() { let x = 1; }\n", "rust")).unwrap();
        assert_eq!(out.error, "");
        assert!(out.ok);
    }

    // Broken braces in Rust are reported.
    #[test]
    fn test_invalid_rust() {
        let ax = test_context();
        let out = check_syntax(&ax, src("fn main() { let x = ;\n", "rust")).unwrap();
        assert_eq!(out.error, "");
        assert!(!out.ok);
        assert!(out.error_count >= 1);
    }

    // Unsupported language sets the top-level error (a check that could not run).
    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = check_syntax(&ax, src("x", "cobol")).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
        assert!(!out.ok);
    }
}
