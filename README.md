# code-parse-tools

Composable multi-language **source-code parsing and structural analysis** nodes
for the [Axiom](https://axiomide.com) marketplace, wrapping the
[tree-sitter](https://tree-sitter.github.io/tree-sitter/) incremental parsing
library and its official grammars.

Every node consumes a `SourceCode` envelope (`text` + `language`) and turns code
into structure: a flattened syntax tree, an S-expression, query matches, symbol
definitions, syntax errors, the node path at a cursor, or structural metrics.
Parsing is fully offline and deterministic — same input, same output.

## Use it from your agent or app

Every node in this package is a **live, auto-scaling API endpoint** on the
[Axiom](https://axiomide.com) marketplace — call it from an AI agent or your own
code, with nothing to self-host.

**📦 See it on the marketplace:**
https://dev.axiomide.com/marketplace/christiangeorgelucas/code-parse-tools@0.1.0

**Hook it up to an AI agent (MCP).** Add Axiom's hosted MCP server to any MCP
client and every node becomes a typed tool your agent can call — search the
catalog, inspect a schema, and invoke it directly.

```bash
# Claude Code
claude mcp add --transport http axiom https://api.axiomide.com/mcp \
  --header "Authorization: Bearer $AXIOM_API_KEY"
```

Claude Desktop, Cursor, or any config-based client:

```json
{
  "mcpServers": {
    "axiom": {
      "type": "http",
      "url": "https://api.axiomide.com/mcp",
      "headers": { "Authorization": "Bearer YOUR_AXIOM_API_KEY" }
    }
  }
}
```

**Call it from the CLI.**

```bash
axiom invoke christiangeorgelucas/code-parse-tools/Parse --input '{ ... }'
```

**Call it over HTTP.**

```bash
curl -X POST https://api.axiomide.com/invocations/v1/nodes/christiangeorgelucas/code-parse-tools/0.1.0/Parse \
  -H "Authorization: Bearer $AXIOM_API_KEY" \
  -H 'Content-Type: application/json' \
  -d '{ ... }'
```

> Input/output schema for each node is on the marketplace page above, or via
> `axiom inspect node christiangeorgelucas/code-parse-tools/Parse`.

### Get started free

Install the CLI:

```bash
# macOS / Linux — Homebrew
brew install axiomide/tap/axiom

# macOS / Linux — install script
curl -fsSL https://raw.githubusercontent.com/AxiomIDE/axiom-releases/main/install.sh | sh
```

**Windows:** download the `windows/amd64` `.zip` from the
[releases page](https://github.com/AxiomIDE/axiom-releases/releases), unzip it,
and put `axiom.exe` on your `PATH`.

Then `axiom version` to verify, `axiom login` (GitHub or Google) to authenticate,
and create an API key under **Console → API Keys**. Docs and sign-up at
**[axiomide.com](https://axiomide.com)**.

## Supported languages

`python`, `javascript`, `typescript`, `tsx`, `go`, `rust`, `java`, `c`, `cpp`,
`json`, `bash` (common aliases like `py`, `js`, `ts`, `golang`, `rs`, `c++`,
`sh` are accepted). An unknown language returns a structured
`UNSUPPORTED_LANGUAGE` error rather than guessing.

## Nodes

| Node | Input → Output | What it does |
|------|----------------|--------------|
| **Parse** | `SourceCode` → `SyntaxTree` | Full concrete syntax tree, flattened (children referenced by index) with grammar types, field names, flags and byte + row/column spans. |
| **SExpression** | `SourceCode` → `SExpr` | The tree as a compact S-expression string — the most readable structural summary. |
| **Query** | `QueryInput` → `QueryResult` | Run a tree-sitter query (S-expression pattern with `@captures`) and return every match with captured node spans and text. |
| **ExtractSymbols** | `SourceCode` → `SymbolList` | Definitions (functions, classes, methods, structs, interfaces, enums, …) with kind, name and span. |
| **CheckSyntax** | `SourceCode` → `SyntaxCheck` | Whether the source parses cleanly, plus the span of every ERROR/MISSING region. |
| **NodeAtPoint** | `PointInput` → `NodePath` | The chain of nodes covering a row/column point — "what am I inside of here?" |
| **Metrics** | `SourceCode` → `CodeMetrics` | Node counts, error count, max nesting depth and top node types. |

## Design

- **One envelope.** Every node takes source as a scalar `text` field, so it
  composes with any node that emits text (e.g.
  `diff-tools ApplyPatch.text → code-parse-tools CheckSyntax.text` to validate a
  patched file still parses).
- **Flat trees.** `SyntaxTree` returns nodes as a flat array with index-based
  children — bounded in size and free of unbounded proto nesting. Recover any
  node's text from its byte offsets against the source you sent.
- **Consistent errors.** Every output has an `error` field: empty on success, a
  stable token (`UNSUPPORTED_LANGUAGE`, `INPUT_TOO_LARGE`, `QUERY_ERROR: …`) on
  failure, with all other fields left at zero. Invalid *source* is not an error —
  it is a successful parse with `has_error` set.
- **Bounded.** Input is capped at ~2 MB (2,000,000 bytes) and every output —
  tree nodes, query matches, symbol lists, S-expression length — is capped with
  a `truncated` flag, so a single call stays under the platform message limit.
  Pathologically deep nesting is rejected with `INPUT_TOO_DEEP` (the recursive
  S-expression renderer runs on an isolated large stack so ordinary deep code is
  fine) — no input crashes the service.

Built for the Axiom marketplace. Licensed **MIT**; tree-sitter and all bundled
grammars are MIT-licensed.
