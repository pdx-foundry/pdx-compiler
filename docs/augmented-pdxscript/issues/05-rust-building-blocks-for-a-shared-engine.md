# Rust building blocks for a shared engine

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

Which Rust libraries and architecture patterns do current language tools use to share one analysis engine between a batch compiler and a language server?

Study rust-analyzer and at least three more Rust language tools that have both a command-line mode and a language server (for example Ruff or ty, Biome, taplo, Oxc). Report for each: how it stores syntax trees (lossless trees such as `rowan`, or its own), how it recomputes after an edit (an incremental query system such as `salsa`, or a full recompute), and which Language Server Protocol library it uses (`lsp-server`, `tower-lsp` or a maintained fork, `async-lsp`).

State the maintenance state of each library as of this date. Then give the options for this project with the trade-offs of each. Note the size of the problem: a Stellaris installation has more than 2,000 script files, and the tool must also index them.

## Answer

Tools that answer cross-file questions (rust-analyzer, ty, Biome) use `salsa` queries. rust-analyzer and Biome use a lossless tree (`rowan` or a copy of it). Tools that check one file at a time (Ruff linter, Oxc, taplo) recompute each changed file. Gleam recompiles per module and reuses cached module data. For the language server, the active choices are `lsp-server` with `gen-lsp-types` (rust-analyzer, Ruff, ty, Gleam) or `tower-lsp-server` (Biome, Oxc). `tower-lsp` has had no release since 2023 and `lsp-types` none since 2024. `salsa` (2026-11-28) and `rowan` (alpha, 2026-10-21) are active but below 1.0.

Measured here: the local parser reads 2,336 vanilla files (34.7 MB) in about 29 ms (tape) or 91 ms (owned tree). Parse cost is small, so the choice depends on cross-file index and check cost, which is not measured. The parser needs comment tokens, a tree for every input, and node identity to serve a language server. The findings give three options: `rowan` plus `salsa`, a lossless tree plus full recompute, and the present parser plus a cache.

Findings: [05-rust-shared-engine](../research/05-rust-shared-engine.md)
