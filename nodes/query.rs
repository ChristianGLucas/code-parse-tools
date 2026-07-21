use crate::axiom_context::AxiomContext;
use crate::gen::messages::{Capture, QueryInput, QueryMatch, QueryResult};
use tree_sitter::{Query, QueryCursor, StreamingIterator};

#[path = "tsutil.rs"]
mod tsutil;

/// Run a tree-sitter query (an S-expression pattern with @captures, e.g.
/// "(function_definition name: (identifier) @fn)") against source code and
/// return every match with its captured nodes — capture name, node type, byte +
/// row/column spans, and the captured source text. This is the precise way to
/// find and extract structural constructs (calls, imports, definitions, string
/// literals, ...) across languages. A malformed query returns a structured
/// QUERY_ERROR with the byte offset; results are capped and flagged `truncated`.
pub fn query(ax: &dyn AxiomContext, input: QueryInput) -> Result<QueryResult, Box<dyn std::error::Error>> {
    let _ = ax;
    if input.query.len() > tsutil::MAX_QUERY_BYTES {
        return Ok(QueryResult { error: "QUERY_TOO_LARGE".to_string(), ..Default::default() });
    }
    let tree = match tsutil::parse_source(&input.language, &input.text) {
        Ok(t) => t,
        Err(e) => return Ok(QueryResult { error: e, ..Default::default() }),
    };
    let language = match tsutil::resolve_language(&input.language) {
        Ok(l) => l,
        Err(e) => return Ok(QueryResult { error: e, ..Default::default() }),
    };
    let ts_query = match Query::new(&language, &input.query) {
        Ok(q) => q,
        Err(e) => {
            return Ok(QueryResult {
                error: format!("QUERY_ERROR: {:?} at byte {}", e.kind, e.offset),
                ..Default::default()
            })
        }
    };
    let capture_names = ts_query.capture_names();
    let src = input.text.as_bytes();
    let mut cursor = QueryCursor::new();
    let mut matches = Vec::new();
    let mut truncated = false;
    let mut output_bytes: usize = 0;
    let mut it = cursor.matches(&ts_query, tree.root_node(), src);
    while let Some(m) = it.next() {
        if matches.len() >= tsutil::MAX_MATCHES || output_bytes >= tsutil::MAX_OUTPUT_BYTES {
            truncated = true;
            break;
        }
        let captures: Vec<Capture> = m
            .captures
            .iter()
            .map(|c| {
                let n = c.node;
                let sp = n.start_position();
                let ep = n.end_position();
                Capture {
                    name: capture_names.get(c.index as usize).copied().unwrap_or("").to_string(),
                    node_type: n.kind().to_string(),
                    start_byte: n.start_byte() as u32,
                    end_byte: n.end_byte() as u32,
                    start_row: sp.row as u32,
                    start_column: sp.column as u32,
                    end_row: ep.row as u32,
                    end_column: ep.column as u32,
                    text: tsutil::slice_text(&input.text, n.start_byte(), n.end_byte()),
                }
            })
            .collect();
        output_bytes += captures.iter().map(|c| c.text.len() + c.node_type.len() + c.name.len() + 32).sum::<usize>();
        matches.push(QueryMatch { pattern_index: m.pattern_index as u32, captures });
    }
    Ok(QueryResult {
        language: tsutil::canonical_language(&input.language),
        match_count: matches.len() as u32,
        truncated,
        matches,
        error: String::new(),
    })
}
