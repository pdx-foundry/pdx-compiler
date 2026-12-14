# Rust building blocks for a shared engine

Ticket: [Rust building blocks for a shared engine](https://linear.app/yeager-j/issue/PDX-9/rust-building-blocks-for-a-shared-engine)
Date of research: 2026-12-03. Web access was available. Library facts come from the crates.io API and GitHub.
Tool facts come from each project's `Cargo.toml` and source files on its default branch, read on this date.

Short names: "LSP" means Language Server Protocol. "CLI" means command-line mode. "AST" means abstract syntax tree. "CST" means concrete (lossless) syntax tree, which keeps comments, whitespace, and error nodes.

## 1. Comparison of tools

| Tool | Syntax tree | Recompute after an edit | LSP library | Sources |
|---|---|---|---|---|
| rust-analyzer | Lossless tree on `rowan`; typed AST layer on top. Tree is a value type, built per file, may be incomplete. | `salsa` incremental queries. A global revision counter cancels stale work. | `lsp-server` (own crate, in the same repo) | [architecture.md](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md), [Cargo.toml](https://github.com/rust-lang/rust-analyzer/blob/master/Cargo.toml), [lsp-server Cargo.toml](https://github.com/rust-lang/rust-analyzer/blob/master/lib/lsp-server/Cargo.toml) |
| ty (in the `astral-sh/ruff` repo) | Plain AST (`ruff_python_ast`). The parser always returns an AST, with errors in a list. | `salsa` queries. The parse query is cached only if the source text is unchanged, because the AST does not implement `Eq`. Eviction limit of 200 parses. | `lsp-server` + `gen-lsp-types` | [ruff_db/parsed.rs](https://github.com/astral-sh/ruff/blob/main/crates/ruff_db/src/parsed.rs), [ty_server Cargo.toml](https://github.com/astral-sh/ruff/blob/main/crates/ty_server/Cargo.toml), [ty README](https://github.com/astral-sh/ty/blob/main/README.md) |
| Ruff (linter and `ruff server`) | Same plain AST and token stream as ty. | No `salsa` in `ruff_linter` or `ruff_server` (their `Cargo.toml` files have no such dependency). Each file is analysed again. | `lsp-server` + `gen-lsp-types` | [ruff_linter Cargo.toml](https://github.com/astral-sh/ruff/blob/main/crates/ruff_linter/Cargo.toml), [ruff_server Cargo.toml](https://github.com/astral-sh/ruff/blob/main/crates/ruff_server/Cargo.toml), [ruff_server README](https://github.com/astral-sh/ruff/blob/main/crates/ruff_server/README.md) |
| Biome | Own lossless tree, `biome_rowan` (a `rowan`-style red-green tree kept in the repo). | `salsa` is a workspace dependency. It powers the module graph, the parse cache, and type inference. The parse cache has a size limit and parses again after eviction. | `tower-lsp-server` | [Cargo.toml](https://github.com/biomejs/biome/blob/main/Cargo.toml), [biome_rowan lib.rs](https://github.com/biomejs/biome/blob/main/crates/biome_rowan/src/lib.rs), [biome_parser/src/db/mod.rs](https://github.com/biomejs/biome/blob/main/crates/biome_parser/src/db/mod.rs), [biome_module_graph README](https://github.com/biomejs/biome/blob/main/crates/biome_module_graph/README.md), [biome_lsp Cargo.toml](https://github.com/biomejs/biome/blob/main/crates/biome_lsp/Cargo.toml) |
| taplo (TOML) | Lossless tree on `rowan` 0.15. | Not stated in the files read. The `Cargo.toml` files show no `salsa`. Treat as a per-document recompute (inference, not verified). | Own crate `lsp-async-stub` on `lsp-types` 0.93 | [Cargo.toml](https://github.com/tamasfe/taplo/blob/master/Cargo.toml), [taplo-lsp Cargo.toml](https://github.com/tamasfe/taplo/blob/master/crates/taplo-lsp/Cargo.toml), [lsp-async-stub Cargo.toml](https://github.com/tamasfe/taplo/blob/master/crates/lsp-async-stub/Cargo.toml) |
| Oxc (oxlint and its language server) | Plain AST in an arena (`oxc_allocator`). Zero-copy, no reference counts. | No incremental system found in the files read. The language server declares full text sync. | `tower-lsp-server` | [ARCHITECTURE.md](https://github.com/oxc-project/oxc/blob/main/ARCHITECTURE.md), [oxc_ast lib.rs](https://github.com/oxc-project/oxc/blob/main/crates/oxc_ast/src/lib.rs), [oxc_language_server README](https://github.com/oxc-project/oxc/blob/main/crates/oxc_language_server/README.md), [Cargo.toml](https://github.com/oxc-project/oxc/blob/main/Cargo.toml) |
| tinymist (Typst) | Typst's own untyped syntax tree (`typst-syntax`). It has a `reparser` module, so it can re-parse only the changed part. | `comemo` memoization (a dependency in the workspace and in `tinymist-query`). | Own crate `sync-ls` on `lsp-types` 0.95. It says it is "inspired by async-lsp". | [typst-syntax lib.rs](https://github.com/typst/typst/blob/main/crates/typst-syntax/src/lib.rs), [tinymist Cargo.toml](https://github.com/Myriad-Dreamin/tinymist/blob/main/Cargo.toml), [sync-lsp Cargo.toml](https://github.com/Myriad-Dreamin/tinymist/blob/main/crates/sync-lsp/Cargo.toml) |
| Gleam compiler | Plain AST (`compiler-core`). | No `salsa` or `rowan` in `compiler-core`. The language server wraps the project compiler so that it "repeatedly recompile[s] the top level package, reusing the information about the already compiled dependency packages". | `lsp-server` + `gen-lsp-types` | [Cargo.toml](https://github.com/gleam-lang/gleam/blob/main/Cargo.toml), [language-server/src/compiler.rs](https://github.com/gleam-lang/gleam/blob/main/language-server/src/compiler.rs), [compiler-core Cargo.toml](https://github.com/gleam-lang/gleam/blob/main/compiler-core/Cargo.toml) |

Notes on how each tool shares code between its CLI and its language server:

- rust-analyzer: the `syntax` crate "knows nothing about salsa or LSP". It is an API boundary. Source: architecture.md, section `crates/syntax`.
- ty: `ty_project` and `ty_server` both depend on `salsa`. The language server is one front end on the same project database. Source: the two `Cargo.toml` files above.
- Biome: the repo has separate crates `biome_service`, `biome_lsp`, and `biome_cli`. Source: [crate list](https://github.com/biomejs/biome/tree/main/crates). I did not read how `biome_service` is split in detail.
- Ruff: a lint rule set lives in `ruff_linter`. `ruff_server` calls it. Source: ruff_server README ("call into Ruff's linter and formatter crates").

Observation from the table. The three tools that handle a whole project with cross-file questions (rust-analyzer, ty, Biome) use `salsa`. The tools that mostly check one file at a time (Ruff linter, Oxc, taplo) recompute per file. Gleam recompiles per module and caches module interfaces. This is an inference from the sources above, not a statement by the projects.

## 2. Libraries and maintenance state

Dates come from the crates.io API and the GitHub API on 2026-12-03. "Last release" is the newest published version.

| Library | Newest version (date) | Newest stable version | Note |
|---|---|---|---|
| `salsa` | 0.28.7 (2026-11-28) | 0.28.7 | Active. Repo pushed 2026-12-03. Pre-1.0. Used by rust-analyzer (0.28.6), ty (0.28.7), Biome (0.28.5). rust-analyzer needs the `salsa_unstable` feature. 11.6 million downloads. [crates.io](https://crates.io/crates/salsa), [rust-analyzer Cargo.toml](https://github.com/rust-lang/rust-analyzer/blob/master/Cargo.toml) |
| `rowan` | 0.18.0-alpha.2 (2026-10-21) | 0.17.0 (2026-08-02) | Active. Last commit 2026-11-24. rust-analyzer already uses 0.18.0-alpha.2. rust-analyzer says rowan "is deliberately kept under 1.0 and always makes semver-incompatible upgrades". [crates.io](https://crates.io/crates/rowan), [architecture.md](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md) |
| `cstree` | 0.14.0 (2026-04-22) | 0.14.0 | Alive but slower. Last push 2026-04-22. 81 thousand downloads, 135 stars. Adds a shared string interner, so trees can be shared between threads. [crates.io](https://crates.io/crates/cstree), [README](https://github.com/domenicquirl/cstree) |
| `lsp-server` | 0.10.0 (2026-07-16) | 0.10.0 | Active. Part of the rust-analyzer repo. Blocking message loop on `crossbeam-channel`, no async runtime. Since 0.8 or later its manifest lists `gen-lsp-types` and the published 0.10.0 dependency list has no `lsp-types`. The rust-analyzer workspace file still pins `lsp-server = 0.7.9` as a version, while the crate source says 0.10.0. I did not resolve this. [crates.io](https://crates.io/crates/lsp-server), [lsp-server Cargo.toml](https://github.com/rust-lang/rust-analyzer/blob/master/lib/lsp-server/Cargo.toml) |
| `lsp-types` | 0.97.0 (2024-06-04) | 0.97.0 | Not updated for 2.5 years. Covers LSP 3.16, with 3.17 behind a `proposed` flag. Newer tools moved away from it (see next rows). [crates.io](https://crates.io/crates/lsp-types), [README](https://github.com/gluon-lang/lsp-types) |
| `gen-lsp-types` | 0.11.0 (2026-07-28) | 0.11.0 | Types generated from the official LSP metamodel. Used by rust-analyzer, Ruff, and Gleam (as `lsp-types`). 1.07 million downloads. [crates.io](https://crates.io/crates/gen-lsp-types), [ruff Cargo.toml](https://github.com/astral-sh/ruff/blob/main/Cargo.toml) |
| `ls-types` | 0.0.6 (2026-03-08) | 0.0.6 | Community types crate used by `tower-lsp-server` 0.23. [crates.io](https://crates.io/crates/ls-types) |
| `tower-lsp` | 0.20.0 (2023-08-11) | 0.20.0 | No release for 3 years. Last push 2024-08-15. 10.7 million downloads. Not recommended for new work. [crates.io](https://crates.io/crates/tower-lsp) |
| `tower-lsp-server` | 0.24.0-rc.1 (2026-09-11) | 0.23.0 (2025-12-07) | Community fork of `tower-lsp`. Active. The rc adds LSP 3.18 methods. Used by Biome (0.23.0) and Oxc (0.24.0-rc.1). [crates.io](https://crates.io/crates/tower-lsp-server), [CHANGELOG](https://github.com/tower-lsp-community/tower-lsp-server/blob/main/CHANGELOG.md) |
| `async-lsp` | 0.2.4 (2026-04-24) | 0.2.4 | Maintained at a slow rate. Last push 2026-08-09. Tower based. Still on `lsp-types` 0.95. [crates.io](https://crates.io/crates/async-lsp), [Cargo.toml](https://github.com/oxalica/async-lsp/blob/master/Cargo.toml) |

Also seen: `comemo` (Typst's memoization, 0.5.1 in the tinymist workspace) and `sync-ls` (tinymist's own LSP crate). I did not check their release dates.

## 3. The local parser (`pdxscript-rs`)

Sources: `/Users/jackson/Developer/pdx-foundry/pdxscript-rs/README.md`, `src/script/tape.rs`, `src/script/ast.rs`, `src/source.rs`.

What it is now:

- Two layers. `parse_tape` makes every grammar decision and returns a flat tape of byte-range tokens. `parse` builds an owned `Document` from the tape (README).
- It has three repairs only: `StrayClosingBrace`, `UnclosedAtEof`, `OperatorLessEntry` (`ast.rs`). All other syntax errors return `Err(SyntaxError)` and no tree (`parser.rs`, `parse` returns `Result<Document, SyntaxError>`).
- Comments and whitespace are skipped. The tape has no comment or trivia tokens (`tape.rs` skips `#` comments in the scanner). The README says "Comments and whitespace are normally discarded".
- Spans are optional on items (`Item.span: Option<Span>`). The tape token has its own byte range and a line.
- Nodes have no identity. A `Document` is an owned value tree. The tape is borrowed and indexes tokens by position.

Measured on this machine today (release build, `tools/jomini-bench`, built into a scratch target folder; the repository was not changed): 2,336 vanilla script files from `common/` and `events/`, 34.7 MB. `parse_tape` 29.1 ms in total. `parse` 90.7 ms in total. The jomini reference parser took 24.6 ms. I did not check if the benchmark uses one thread. I did not run on a mod.

What it would need to gain for a language server (input for a later decision, not a decision):

1. Trivia: comment and whitespace tokens on the tape, so that comments are kept and the formatter or "fix" actions can edit without loss.
2. Recovery for more errors: today most syntax errors return `Err` with no tree. A language server needs a partial tree plus a list of errors for every input, as ty and Ruff do.
3. Stable node identity: either a lossless tree with a node handle (as `rowan` gives), or a stable id such as "file + index in the tape" plus a rule for keeping ids across edits. Without one, cross-file queries cannot name a node.
4. Parsing of the added syntax of the new language (outside this ticket).
5. The tape holds `&str` borrows, so an incremental cache must keep the text alive next to the tape.

## 4. Options for this project

Size of the problem. A Stellaris installation has 2,336 script files in `common/` and `events/` (34.7 MB) on this machine. The `find` count with the `.txt` filter gave 2,351 files. The measured parse cost for all of them is about 30 ms (tape) to 91 ms (owned tree). Source: the benchmark above. The tool must also parse the mod, and it must index ids, scripted triggers, effects, and similar names across all files.

### Option A. Lossless tree (`rowan`) plus `salsa` queries

Match rust-analyzer and Biome.

- Build: a `rowan` CST for each file, a typed layer on top, and `salsa` queries for parse, index, reference checks, and scope checks. The CLI and the language server run the same queries.
- Good: an edit re-runs only the queries that depend on the changed file. Query results are shared between the CLI and the language server. Cancellation of stale work is built in. Biome and ty show that this pattern works in a CLI and a language server at once.
- Cost: the largest build. Both libraries are pre-1.0 and make breaking changes (rust-analyzer says so for `rowan`; `salsa` is at 0.28 and `rust-analyzer` needs an unstable feature). `salsa` needs query results that implement `Eq`, or `no_eq` (ty hits this with its AST). Cancellation uses unwinding in rust-analyzer (architecture.md, section Cancellation). The owner must learn the `salsa` model.
- Fit: the parse cost is small (about 0.1 s for all vanilla files), so most of the benefit comes from the cross-file index and the checks, not from parsing. Whether those are slow is not known yet.

### Option B. Lossless tree (`rowan` or an extended tape) plus a full recompute on each change

Match Ruff, Oxc, and taplo in spirit.

- Build: keep a lossless tree for each open file. On a change, parse that file again, then update a plain index (a hash map from name to place) for that file. Run checks for the changed file and for its dependants. The CLI runs the same functions over all files.
- Good: small and easy to debug. No framework risk. The parse cost per file is tiny. The 2,336-file cold index costs about 0.1 s of parse time (measured above), plus the cost of indexing, which is not measured.
- Cost: the author writes the "what depends on what" logic by hand. This is where bugs enter: a stale diagnostic after an edit in a different file. Costly checks (for example, a scope check that follows scripted triggers across files) run again every time unless the author adds a cache. There is no built-in cancellation.
- Fit: good if the whole-project checks run in well under one second. This is not known yet.

### Option C. The present parser with a small cache

- Build: keep `parse_tape` and `parse`. Add comments (see section 3) only where needed. Cache each file's tape and owned tree by file path and content hash. A change parses one file again. Cross-file indexes are rebuilt from the cached trees.
- Good: least change. The parser is already fast and tested against the vanilla corpus (`VERIFICATION.md`).
- Cost: no node identity and no trivia, so a formatter, rename, and "fix" actions are hard or impossible without the changes in section 3. Recovery from most errors needs new code. This option would likely turn into Option B later.
- Fit: only if the first version is a checker without edits to source text.

### Library choices that follow from any option

- LSP layer, blocking (`lsp-server` + `gen-lsp-types`): used by rust-analyzer, Ruff, ty, and Gleam. Simple. No async runtime. It matches `salsa` well, because `salsa` work is blocking and runs on threads.
- LSP layer, async (`tower-lsp-server`): used by Biome and Oxc. Do not use `tower-lsp` (no release since 2023-08-11). `async-lsp` is an alternative with a slower release rhythm.
- Do not use `lsp-types` 0.97 for a new project without checking the need for LSP 3.17 or 3.18 features. It has had no release since 2024-06-04.
- Tree library: `rowan` (most used, most tested by rust-analyzer, pre-1.0) or `cstree` (thread-shareable, smaller user base). A hand-written tree is also an option, as Typst and Biome show.

## Facts not found

- Whether the tools in Section 1 that I marked "inference" (taplo recompute model, Oxc language server recompute model) really recompute fully. I read manifests and READMEs, not the server main loops.
- How `biome_service` shares its work between `biome_cli` and `biome_lsp` in detail.
- Release dates for `comemo` and `sync-ls`.
- Whether the benchmark in `tools/jomini-bench` uses one thread.
- The cost of building a cross-file index (ids, scripted triggers, effects) over 2,336 files. Only the parse cost was measured. The cwtools rule checks have no cost estimate yet.
- The size of a large real mod, and the memory use of 2,336 lossless trees (rust-analyzer, ty, and Biome all add eviction limits for parsed trees, which suggests memory matters at scale; no figure was found for a project of this size).
- Why the rust-analyzer workspace `Cargo.toml` pins `lsp-server = "0.7.9"` while `lib/lsp-server/Cargo.toml` says 0.10.0 (likely a path override; not checked).
- Whether the oxc and Biome ASTs keep comments in a form a formatter can use (not read).
