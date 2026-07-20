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
}
