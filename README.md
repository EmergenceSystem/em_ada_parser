# em_ada_parser

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Emergence agent — parses Ada source code into an [AlephTree](https://github.com/aleph-lang/aleph-syntax-tree) intermediate representation.

This agent is the Emergence network integration of the [`adaparser`](https://crates.io/crates/adaparser) aleph-lang crate.

---

## Role in the Aleph pipeline

```
Ada source code
      |  em_ada_parser  (this agent)
  AlephTree (JSON)
      |  em_betareduction / em_constant_folding  (optional transforms)
  AlephTree (JSON)
      |  em_erlang_gen / em_gleam_gen / ...  (generator)
   Target code
```

Parser agents are the first stage of the Aleph transpiler pipeline orchestrated by `em_aleph_queen`.

---

## Query protocol

**Input** (`body`): raw Ada source code (plain string)

**Output**: JSON array containing one `aleph_tree` embryo:
```json
[{
  "type": "aleph_tree",
  "properties": {
    "source_language": "ada",
    "tree": { ... }
  }
}]
```

---

## Capabilities

```rust
vec!["parser", "ada"]
```

---

## Deployment

```bash
git clone https://github.com/EmergenceSystem/em_ada_parser
cd em_ada_parser
cargo build --release
./target/release/em_ada_parser
```

Configure via environment variables (from `em_filter`):
- `EM_DISCO_NODES` — comma-separated `host:port` list (default: `localhost:8080`)
- `EM_FILTER_JWT` — optional JWT token
- `EM_FILTER_RECONNECT_MS` — reconnect delay in ms (default: 5000)
