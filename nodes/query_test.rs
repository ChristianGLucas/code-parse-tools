#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::QueryInput;
    use crate::query::query;
    use super::testctx::test_context;

    fn qi(text: &str, language: &str, q: &str) -> QueryInput {
        QueryInput { text: text.to_string(), language: language.to_string(), query: q.to_string() }
    }

    // Golden/oracle: two functions named by construction; the query must capture
    // exactly those two names, with the capture text matching the source.
    #[test]
    fn test_capture_function_names() {
        let ax = test_context();
        let text = "def alpha(): pass\ndef beta(): pass\n";
        let out = query(&ax, qi(text, "python", "(function_definition name: (identifier) @fn)")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "python");
        assert_eq!(out.match_count, 2);
        let names: Vec<&str> = out.matches.iter().flat_map(|m| m.captures.iter()).map(|c| c.text.as_str()).collect();
        assert_eq!(names, vec!["alpha", "beta"]);
        // capture metadata is populated
        let c0 = &out.matches[0].captures[0];
        assert_eq!(c0.name, "fn");
        assert_eq!(c0.node_type, "identifier");
        // span slices back to the same text
        assert_eq!(&text.as_bytes()[c0.start_byte as usize..c0.end_byte as usize], b"alpha");
    }

    // A query with no matches returns an empty (not errored) result.
    #[test]
    fn test_no_matches() {
        let ax = test_context();
        let out = query(&ax, qi("x = 1\n", "python", "(class_definition) @c")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.match_count, 0);
        assert!(out.matches.is_empty());
    }

    // A malformed query is a structured QUERY_ERROR, not a crash.
    #[test]
    fn test_malformed_query() {
        let ax = test_context();
        let out = query(&ax, qi("x = 1\n", "python", "(function_definition name: (identifier @fn")).unwrap();
        assert!(out.error.starts_with("QUERY_ERROR"), "got {}", out.error);
        assert_eq!(out.match_count, 0);
    }

    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = query(&ax, qi("x", "cobol", "(x) @y")).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
    }

    #[test]
    fn test_deterministic() {
        let ax = test_context();
        let text = "def a(): pass\ndef b(): pass\ndef c(): pass\n";
        let q = "(function_definition name: (identifier) @fn)";
        let a = query(&ax, qi(text, "python", q)).unwrap();
        let b = query(&ax, qi(text, "python", q)).unwrap();
        assert_eq!(a.match_count, b.match_count);
        let na: Vec<&str> = a.matches.iter().flat_map(|m| m.captures.iter()).map(|c| c.text.as_str()).collect();
        let nb: Vec<&str> = b.matches.iter().flat_map(|m| m.captures.iter()).map(|c| c.text.as_str()).collect();
        assert_eq!(na, nb);
        assert_eq!(na, vec!["a", "b", "c"]);
    }
}
