# Architecture Decision Records

Decisions about joshua — what we chose, the context, and the consequences we accept. Use these when a future reader would reasonably ask *"why did we do it this way?"*

## Conventions

- **Filename**: `NNNN-kebab-case-title.md`, zero-padded to four digits. Never renumber.
- **One decision per ADR.** If a decision supersedes a prior one, add a new ADR and set the old one's status to `Superseded by NNNN`.
- **Status lifecycle**: `Proposed` → `Accepted` → (optionally) `Superseded` or `Deprecated`.
- Use [`template.md`](template.md) as the starting point.

## ADR vs. architecture note vs. guide

| Kind | Lives in | Answers |
|---|---|---|
| ADR | `docs/adr/` | *Why did we choose X over Y?* |
| Architecture note | `docs/architecture/` | *What non-obvious constraint is true about the code?* |
| Guide | `docs/guides/` | *How do I do X?* |

## Index

| # | Decision |
|---|---|
| [0001](0001-port-to-cyrius.md) | Port to Cyrius as 1.0.0: Rust 0.2.0 says what, accuracy says how much |
| [0002](0002-differences-from-rust.md) | What is different from Rust 0.2.0, a list that grows |
| [0003](0003-one-error-limit.md) | One error limit for every function |
| [0004](0004-joshua-beside-kiran.md) | joshua decides and remembers, kiran shows |
| [0005](0005-bayan-reads-and-writes-json.md) | bayan reads and writes joshua's JSON, and nobody goes around a dependency unasked |
