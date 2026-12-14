# Map: Augmented PDXScript

Label: wayfinder:map

## Destination

A design that is ready to build, for a language that augments PDXScript for Stellaris mods in the way TypeScript augments JavaScript. The design has three parts:

1. A language specification: each added feature, its syntax, its checks, and the PDXScript it emits.
2. The architecture of the compiler, the language server, and the editor plugins.
3. A build order.

This map builds no product code. It produces decisions and throwaway prototypes only.

## Notes

**Domain.** Stellaris modding. The source of proven behavior is the pdx-ts SDK at `/Users/jackson/Developer/pdx-foundry/pdx-ts-sdk` (read `README.md`, `CONTEXT-MAP.md`, and `packages/docs-site/content/docs/guides/` and `concepts/`). The new language replaces that SDK for authors because the TypeScript form of a mod is longer than the PDXScript it emits.

**Fixed at charting (these have no ticket; do not reopen them in a ticket session):**

- **Superset rule.** Valid PDXScript keeps its meaning, with one exception for quoted values in localization fields. [Localization next to the definition](issues/15-localization-next-to-the-definition.md)
- **Output.** The compiler emits a plain mod folder (PDXScript, localization, assets, descriptor). There is no runtime. The first version is for Stellaris only.
- **Relation to pdx-ts.** No interoperation. No TypeScript imports.
- **Base checks need no new syntax.** Scope checks, checked references (the mod's own ids and vanilla ids), parameter checks for scripted triggers and effects, and field validation from the rules all work on plain PDXScript. Each reports an error with a source location.
- **Authoring features in scope.** Localization next to the definition, feature-oriented source files, event scope contracts, on-action wiring.
- **Build-time generation** is specified in [Build-time generation](issues/19-build-time-generation.md).
- **Rule data.** The compiler uses the community cwtools config (`.cwt` files). An error in the config is corrected by a pull request to the config.
- **Parser.** Reuse `/Users/jackson/Developer/pdx-foundry/pdxscript-rs`. It is the owner's crate and can be changed as needed.
- **Tools.** One language server that speaks the Language Server Protocol. Editor plugins are thin clients of it. The two editors are VS Code and JetBrains.
- **Audience.** Public release to other modders.

**Language examples.** [Eleven Seconds Early](echo.pdx) shows a recursive technology ladder. [A Signal in the Dust](mapped-event-options.pdx) shares triggers across twelve options. [Research grants](research-grants.pdx) combines two tables. The [Rust-like design](prototypes/rust-like/README.md) and [earlier inline scripts](prototypes/inline-scripts/README.md) are historical experiments.

**Terms.**

- *Source file*: a file in the augmented language.
- *Emitted mod*: the plain mod folder that the compiler writes.
- *Rule data*: the cwtools config.
- *Vanilla data*: ids and signatures supplied by the selected Stellaris library.
- *Language server*: the one process that gives diagnostics, completion, and navigation to all editors.
- *Editor plugin*: a thin client of the language server for one editor.

**How to work a ticket.**

- Grilling tickets: call the `grilling` and `domain-modeling` skills. Create `GLOSSARY.md` at the repo root when the first term is resolved.
- Prototype tickets: call the `prototype` skill. Put the prototype under `docs/augmented-pdxscript/prototypes/` and link it from the ticket.
- Research tickets: call the `research` skill. This repo has no commits and no remote, so findings go to `docs/augmented-pdxscript/research/<NN>-<slug>.md` and not to a branch. The ticket links to the findings file.
- Tracker conventions: `Status:` is `open`, `claimed`, or `resolved`. `Blocked by:` lists ticket numbers. The frontier is each ticket that is open and has no unresolved blocker.

**Standing preferences.** Write in Simplified Technical English. Keep answers short. Refer to a ticket by its name, with the link.

**Local resources.**

- pdx-ts SDK: `/Users/jackson/Developer/pdx-foundry/pdx-ts-sdk`
- Parser: `/Users/jackson/Developer/pdx-foundry/pdxscript-rs` (`GRAMMAR.md`, `VERIFICATION.md`)
- cwtools config, owner's fork: `/Users/jackson/Developer/pdx-foundry/cwtools-stellaris-config`
- cwtools config, DragonKnightOfBreeze fork: `/Users/jackson/Developer/cwtools-stellaris-config`

## Decisions so far

<!-- one line per resolved ticket: name with link, then the gist -->

- [What the cwtools rule language requires of a checker](issues/01-what-the-cwtools-rule-language-requires-of-a-checker.md): about 40 constructs; the hard ones need indexes of the full project (scope chains, `value_field`, complex enums). Both local config copies use the Paradox Language Support dialect, which the CWTools source does not read in full (for example `## scopes` on about 2,300 rules). The pdx-ts generator is not a checker; about 30 of its 200 overlay rows state real config errors.
- [What the compiler needs from a Stellaris installation](issues/07-what-the-compiler-needs-from-a-stellaris-installation.md): ids for 44 registries, events with scope and kind, scripted trigger and effect names with parameters, localization keys, sprite and sound ids. A direct read is 2,918 files and about 59 MB. Scope inference for scripted triggers and effects is proven on only 27% of definitions.
- [Which cwtools config to follow](issues/02-which-cwtools-config-to-follow.md): three copies, all MIT. Upstream is nearly stopped at about 4.3.7. The DragonKnightOfBreeze copy is current (4.6.0), merges pull requests in less than one hour, and is the config of Paradox Language Support. The owner's fork is at 4.5.0 and has 20 fixes that the DragonKnightOfBreeze copy lacks. No copy tags game versions.
- [What PDXScript already provides for reuse and generation](issues/04-what-pdxscript-already-provides-for-reuse-and-generation.md): native PDXScript reuses text (`$PARAM$`, `inline_script`) and does small load-time arithmetic (`@[ ]`, no power operator). It cannot make a family of definitions. Of the five SDK build-time cases, three are covered in part and two (display-name helper, build variants) are not covered.
- [Rust building blocks for a shared engine](issues/05-rust-building-blocks-for-a-shared-engine.md): tools that analyze across files use `salsa` (rust-analyzer, ty, Biome); tools that work file by file recompute. `lsp-server` and `tower-lsp-server` are the two live protocol libraries. `pdxscript-rs` parses 2,336 vanilla files in less than 100 ms, so the cost of the index and the checks, not of parsing, decides the architecture. Three options are given.
- [How CWTools and Paradox Language Support work today](issues/03-how-cwtools-and-paradox-language-support-work-today.md): CWTools is VS Code only, MIT, slow to update, has no rename, and uses 4 to 11 GB of memory by user reports. Paradox Language Support is JetBrains only, GPL-3.0, released each few weeks, and does not use the Language Server Protocol. A second tool on `.txt` files causes duplicate messages or a lost file type; a new file extension avoids this for source files but not for the emitted files.
- [How VS Code and JetBrains attach to a language server](issues/06-how-vs-code-and-jetbrains-attach-to-a-language-server.md): VS Code needs a small client extension, and a package for each platform can carry the server program. JetBrains has two clients: the platform's own (free since 2025.2, rename since 2026.1.1) and LSP4IJ (all editions from 2024.2, but users must install it). All three cover the ten protocol features in the table. JetBrains has no package for each platform, so the server program is downloaded or found on the path.
- [How a feature looks in the augmented language](issues/08-how-a-feature-looks-in-the-augmented-language.md): augment in place. Each item keeps the shape `key = { }`. Added syntax is a type after the key (`resonance_theory: technology = { }`) and plain added fields in the block (`name`, `desc`, `from = system`). On-action wiring is not a field of the event, so that the weights of one on-action stay in one place. A flag is declared with its type (`country_flag = <id>`), and a use with a different type is an error. Rejected: annotations in comments, sigils, and declarations with a keyword and no `=`. The localization ticket decides how to distinguish text from a key.

- [How noisy rule checks are on real script](issues/10-how-noisy-rule-checks-are-on-real-script.md) — Apply all matching event subtypes. Mark both duplicate fields and show the rule behind a scope mismatch. Vanilla army costs expose a conflict in the declared type of `from`.

- [Scope checking model](issues/11-scope-checking-model.md) — Blocks inherit scope unless a rule changes it. Scripted triggers and effects use declared or inferred scopes. Saved event targets can have a declared type.

- [Reference checking and the set of known ids](issues/12-reference-checking-and-the-set-of-known-ids.md) — Check references by kind across the mod, vanilla, and named dependencies. Flag names can be shared across kinds, including in declarations.

- [Strictness, escape hatches, and wrong rules](issues/13-strictness-escape-hatches-and-wrong-rules.md) — Definite rule violations stop all builds. Authors can cast a scope at one use, suppress one diagnostic code on the next line, or correct a rule for the project.

- [Id minting from a mod prefix](issues/14-id-minting-from-a-mod-prefix.md) — Authors write the exact game id at definitions and references, including event namespaces. Prefixes are an author naming choice.

- [Localization next to the definition](issues/15-localization-next-to-the-definition.md) — An unquoted value refers to a key, a quoted value supplies English text, and a language block supplies translations. Hand-written files can add languages for the same key.

- [Feature-oriented source files and project layout](issues/16-feature-oriented-source-files-and-project-layout.md) — An explicit tree of `.pdx` modules selects what ships. Each top-level module and its descendants share an output name. Existing mod files pass through at their original paths.

- [Event scope contracts](issues/17-event-scope-contracts.md) — Events can declare individual `FROM` slots. Calls and on-actions are checked against those slots. A top-level declaration can give a saved event target a scope type.

- [On-action wiring](issues/18-on-action-wiring.md) — Top-level hook blocks contribute ordinary and weighted events in module order. Repeated blocks combine in Stellaris. Calls to custom hooks are checked against the attached events.

- [Build-time generation](issues/19-build-time-generation.md) — Macros support optional types, ordered loops, build conditions and bounded recursion. The editor traces generated entries to source.

- [Rule data supply](issues/20-rule-data-supply.md) — The compiler and language server bundle tested rules from DragonKnightOfBreeze. Projects can pin a commit and download it on request. Each process parses the rules once.

- [Vanilla data supply](issues/21-vanilla-data-supply.md) — Checking and building work without Stellaris. Projects use the bundled Stellaris library, pin a published revision or select a locally generated library by path.

- [Engine architecture shared by the compiler and the language server](issues/22-engine-architecture-shared-by-the-compiler-and-the-language-server.md) — One Rust engine uses lossless `rowan` trees and Salsa for incremental analysis. The editor can use partial results. Only a checked mod can be rendered.

- [Language server features for the first version](issues/23-language-server-features-for-the-first-version.md) — Editors and coding agents share one standalone server. Build diagnostics and navigation first, then completion, previews and editing tools.

- [Editor plugins and life next to existing tools](issues/24-editor-plugins-and-life-next-to-existing-tools.md) — Both plugins provide editing features only in `.pdx` files. Project checks, Find References and safe renames also cover hand-written game script.

- [Scripted trigger and effect declarations](issues/25-scripted-trigger-and-effect-declarations.md) — Native definitions infer their signatures. Function declarations can specify scopes, typed parameters and defaults. Calls keep PDXScript syntax and can supply trigger and effect blocks.

- [Other mods and external id declarations](issues/26-other-mods-and-external-id-declarations.md) — Check references against local mods, installed Workshop items or portable dependency libraries. External declarations supply missing ids and optional signatures without affecting game load order.

- [Reading Stellaris localization files](issues/27-reading-stellaris-localization-files.md) — One reader checks language headers against filenames and recovers after malformed entries. Portable libraries list the languages available for each key.

- [Macro declarations and invocation](issues/41-inline-script-declarations-and-invocation.md) — Macros bind their own labels and defaults. They resolve private names where declared and generate script where called.

- [Iteration and conditional compilation](issues/42-iteration-and-conditional-compilation.md) — Loops visit ordered entries, value lists and integer ranges. Build conditions select what expands. `break!` and `continue!` stay within the same macro and PDXScript block.

- [Build-time syntax and expansion rules](issues/29-build-time-syntax-and-expansion-rules.md) — `$name` preserves the value's type. `!{...}` constructs text or tokens. Nested calls, loops and conditions expand complete items in source order.

## Not yet specified

- **Asset checks.** How source files refer to textures, meshes, and sounds, and which of these references are checked.
- **Compiler commands and safe writing.** Which commands the compiler has (check, build, install, watch), how to request downloads and generation under [Rule data supply](issues/20-rule-data-supply.md), [Vanilla data supply](issues/21-vanilla-data-supply.md) and [Other mods and external id declarations](issues/26-other-mods-and-external-id-declarations.md), how it writes the emitted mod without damage to files that it does not own, and how the emitted PDXScript is formatted.
- **Game errors back to source.** How a line in the game's `error.log`, which names an emitted file, points back to a source file.
- **User documentation.** What documentation a public release needs.
- **Quality gates for the tool.** How the compiler is tested against vanilla files and real mods.
- **Specification and build order.** The last step: assemble the resolved tickets into the specification, the architecture, and the build order.

## Out of scope

- **General-purpose build code** — Keep generation in PDXScript. Exclude embedded Rust or TypeScript execution, mutable variables, reassignment, general-purpose functions and return values.
- **User-defined generics and recoverable build errors** — Defer generic declarations, `Result`, `Option` and `?`. Built-in types such as `entries<technology, string>` remain available.
- **Independent script values and custom validation** — Macros can accept script blocks. Storing script as a first-class value and writing custom checks such as `require` are outside the first release.

- **Strict mode** — The first release uses the existing [build policy](issues/13-strictness-escape-hatches-and-wrong-rules.md). An option to make unresolved checks stop a build can wait until after release.
- [Patching vanilla definitions](issues/28-patching-vanilla-definitions.md) — Compiler-assisted patches need complete game definitions. First-release builds must work without Stellaris. Hand-written replacements remain supported.
- **Test interpreter** (the `sdk-testing` simulator): a tool around the language, not the language.
- **Solar-system previews**: a tool around the language.
- **Project scaffolder** (`create-stellaris-mod`): a tool around the language.
- **Migration tool from pdx-ts**: the two tools do not interoperate.
- **Other Paradox games**: the first version is for Stellaris only.
- **Engine-derived rules** (`atlas`, `native`, `pdx-scribe`): tried, and found infeasible. The cwtools config is the rule data.
