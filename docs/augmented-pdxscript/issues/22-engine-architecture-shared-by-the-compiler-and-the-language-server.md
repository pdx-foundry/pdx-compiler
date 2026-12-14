# Engine architecture shared by the compiler and the language server

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 05, 10
Map: [Augmented PDXScript](../map.md)

## Question

What is the structure of the one analysis engine that the compiler and the language server share?

Decide:

- The crates and what each one owns (syntax, rule data, vanilla data, analysis, emit, command line, language server).
- The form of the syntax tree. A language server needs a tree that keeps comments and whitespace and that survives syntax errors. `pdxscript-rs` discards comments and stops on some errors at this time. Decide the direction of its change (the exact change list stays in the map's "Not yet specified").
- How the engine recomputes after an edit: an incremental query system, or a full recompute that is fast enough.
- The stages from source text to emitted mod, and which stage owns each kind of check.
- Where build-time type checking, expansion for the selected settings, generated id indexing, and source locations fit in those stages. [Build-time generation](19-build-time-generation.md)
- Which Language Server Protocol library to use.

Inputs: [Rust building blocks for a shared engine](05-rust-building-blocks-for-a-shared-engine.md), the time and memory figures from [How noisy rule checks are on real script](10-how-noisy-rule-checks-are-on-real-script.md), and the SDK guide `guides/the-pipeline.md`.

## Answer

The command line and the language server use one Rust analysis library. Given identical inputs, both must produce the same analysis results. Only the command line needs to render and write a build.

### Crate boundaries

| Crate | Responsibility |
| --- | --- |
| `pdxscript-rs` | Parse plain or augmented PDXScript in a selectable mode. Produce a lossless `rowan` tree that preserves comments, whitespace and errors, even for incomplete input. |
| `pdx-rules` | Parse the selected cwtools rules, resolve aliases, apply project overrides and expose a typed rule model. |
| `pdx-stdlib` | Supply the core library and load the selected Stellaris library. |
| `pdx-project` | Read configuration, follow module declarations, locate dependencies and collect filesystem inputs. |
| `pdx-analysis` | Own incremental analysis, generation, semantic checks, diagnostics, output planning and construction of a checked mod. |
| `pdx-emit` | Render a checked mod into files in memory. |
| `pdx-cli` | Handle command-line requests and coordinate loading, checking, rendering and writing. |
| `pdx-lsp` | Manage editor documents, protocol messages and request scheduling. |

Start build-time generation as a self-contained module in `pdx-analysis`. Keep its type checker and evaluator behind a small interface so they can move to a crate if their dependencies become independent.

### From source to output

These are logical stages. Salsa determines which computations an edit requires.

1. **Load.** Supply all inputs to analysis in memory. The engine never reads the filesystem. Reuse the parsed rule revision across edits and derive the effective rules for the project. See [Rule data supply](20-rule-data-supply.md) and [Vanilla data supply](21-vanilla-data-supply.md).
2. **Parse.** Keep a syntax tree for each file. Recover from errors so later entries remain available to the editor.
3. **Check build-time code.** Resolve names and check macro declarations, arguments, substitutions, settings and both branches of each build-time conditional.
4. **Expand.** Evaluate the selected settings, loops and macro calls. Put generated entries in source order alongside handwritten entries. Share origin records that trace each generated entry through nested calls, iteration values, arguments and source entries. See [Build-time generation](19-build-time-generation.md).
5. **Index.** Collect all identifiable definitions in the selected build, including incomplete definitions. A missing field in `tech_resonance_1` must not cause a false unknown-reference error in a technology that names it as a prerequisite.
6. **Interpret.** Use the active rule model to refine fields and values. Apply matching subtypes and check required fields, repetition and value forms. Preserve ordered entries and their locations.
7. **Resolve and check.** Resolve references by kind against the complete index and external inputs. Check scopes, scripted parameters, event contracts, on-actions and localization.
8. **Plan output.** Assign logical paths, account for pass-through files and report conflicting path claims or localization entries with both sources. See [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).
9. **Construct a checked mod.** Only analysis can construct a `CheckedMod`. Every blocking error must be resolved before this step succeeds.
10. **Render.** `pdx-emit` accepts only a `CheckedMod` and returns a `RenderedMod` with the planned contents. It preserves the original bytes of pass-through files.
11. **Write.** The write or install operation places the rendered files on disk. A check can stop before rendering.

### Generating and placing script

First expand a macro into ordered, structured script items with their source origins. Then place those items in the enclosing block at the call site. A stream of items is sufficient. Only rendering turns them into file text.

Resolve macro-local names where the macro is defined. Check generated items against the rules and game scope where they are placed. Keep both locations for diagnostics. See [Script blocks as macro arguments](40-script-blocks-as-template-arguments.md) for caller-supplied blocks and [Recursive expansion and execution limits](43-recursive-expansion-and-execution-limits.md) for expansion limits.

Call `reward_options!` from [A Signal in the Dust](../mapped-event-options.pdx) in a country event and again inside its `trigger`. The first call adds options in row order. Only the second should report that `option` is invalid there. Mark that call and link to the macro body.

### What the types guarantee

Each stage keeps the facts it establishes. Rust types express stable language concepts. The active rules supply game-specific constraints at runtime, so changing a rule pin or override does not require rebuilding the compiler.

For example, the rules establish that a prerequisite requires a technology. Successful lookup adds a handle to the matching definition. Later consumers can use that handle directly. An allowed suppression or uncertainty stays explicit and cannot stand in for a successful lookup. A checked mod satisfies the [build policy](13-strictness-escape-hatches-and-wrong-rules.md), including its permitted exceptions.

### Editing and incremental correctness

The language server uses `lsp-server` and `gen-lsp-types`. One message loop applies project changes, including unsaved edits that take precedence over disk contents. Workers query consistent snapshots. Cancel obsolete work or discard stale results. Keep protocol types and scheduling in `pdx-lsp`.

Salsa tracks inputs and dependencies. Parse at file level. Reuse results for individual definitions, expansions and semantic checks where practical. Add finer caching only when measurements justify it. A failed expansion still permits analysis of unrelated definitions.

Each stage reports structured diagnostics with stable codes, severity, shared wording and source locations. The command line and editor control presentation. Use expansion origins to mark the argument or table cell that needs correction, or report a shared macro mistake once.

Test incremental analysis against a fresh engine after each edit in a sequence. Include creating and renaming a referenced technology, changing build settings and undoing the rename. Compare observable results, including diagnostics, locations and resolved references.
