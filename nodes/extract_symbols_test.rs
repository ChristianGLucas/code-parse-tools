#[cfg(test)]
#[path = "testctx.rs"]
mod testctx;

#[cfg(test)]
mod tests {
    use crate::gen::messages::SourceCode;
    use crate::extract_symbols::extract_symbols;
    use super::testctx::test_context;

    fn src(text: &str, language: &str) -> SourceCode {
        SourceCode { text: text.to_string(), language: language.to_string() }
    }

    // Oracle by construction: a class with a method plus a top-level function.
    // Names and kinds are known from the source we wrote.
    #[test]
    fn test_python_symbols() {
        let ax = test_context();
        let text = "class C:\n    def m(self):\n        return 1\ndef f():\n    return 2\n";
        let out = extract_symbols(&ax, src(text, "python")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.language, "python");
        let got: Vec<(&str, &str)> = out.symbols.iter().map(|s| (s.kind.as_str(), s.name.as_str())).collect();
        assert!(got.contains(&("class", "C")), "got {:?}", got);
        assert!(got.contains(&("method", "m")), "got {:?}", got);
        assert!(got.contains(&("function", "f")), "got {:?}", got);
        assert_eq!(out.count as usize, out.symbols.len());
        // spans slice back to the declared name in the source
        let c = out.symbols.iter().find(|s| s.name == "C").unwrap();
        assert_eq!(&text.as_bytes()[c.start_byte as usize..c.end_byte as usize][..7], b"class C");
    }

    #[test]
    fn test_rust_symbols() {
        let ax = test_context();
        let text = "fn main() {}\nstruct S { x: i32 }\nenum E { A, B }\ntrait T {}\n";
        let out = extract_symbols(&ax, src(text, "rust")).unwrap();
        assert_eq!(out.error, "");
        let got: Vec<(&str, &str)> = out.symbols.iter().map(|s| (s.kind.as_str(), s.name.as_str())).collect();
        assert!(got.contains(&("function", "main")), "got {:?}", got);
        assert!(got.contains(&("struct", "S")), "got {:?}", got);
        assert!(got.contains(&("enum", "E")), "got {:?}", got);
        assert!(got.contains(&("trait", "T")), "got {:?}", got);
    }

    #[test]
    fn test_go_symbols() {
        let ax = test_context();
        let text = "package main\nfunc F() {}\ntype R struct{}\n";
        let out = extract_symbols(&ax, src(text, "go")).unwrap();
        assert_eq!(out.error, "");
        let got: Vec<(&str, &str)> = out.symbols.iter().map(|s| (s.kind.as_str(), s.name.as_str())).collect();
        assert!(got.contains(&("function", "F")), "got {:?}", got);
        assert!(got.iter().any(|(_, n)| *n == "R"), "got {:?}", got);
    }

    // JSON has no definitions: an empty list, not an error.
    #[test]
    fn test_json_has_no_symbols() {
        let ax = test_context();
        let out = extract_symbols(&ax, src("{\"a\": 1}", "json")).unwrap();
        assert_eq!(out.error, "");
        assert_eq!(out.count, 0);
        assert!(out.symbols.is_empty());
    }

    #[test]
    fn test_unsupported_language() {
        let ax = test_context();
        let out = extract_symbols(&ax, src("x", "cobol")).unwrap();
        assert_eq!(out.error, "UNSUPPORTED_LANGUAGE");
        assert_eq!(out.count, 0);
    }

    #[test]
    fn test_source_order_and_determinism() {
        let ax = test_context();
        let text = "def a(): pass\ndef b(): pass\ndef c(): pass\n";
        let out = extract_symbols(&ax, src(text, "python")).unwrap();
        let names: Vec<&str> = out.symbols.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["a", "b", "c"]);
    }
}
