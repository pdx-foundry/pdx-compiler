# What the compiler needs from a Stellaris installation

Ticket: [What the compiler needs from a Stellaris installation](https://linear.app/yeager-j/issue/PDX-6/what-the-compiler-needs-from-a-stellaris-installation)

Paths below that start with `SDK/` mean `/Users/jackson/Developer/pdx-foundry/pdx-ts-sdk/`. Paths that start with `RS/` mean `/Users/jackson/Developer/pdx-foundry/pdxscript-rs/`. Paths that start with `GAME/` mean the local Stellaris folder (`~/Library/Application Support/Steam/steamapps/common/Stellaris`).

## Summary

- The SDK reads six kinds of data from an installation: content ids, event ids with scope and kind, scripted trigger and effect names with parameters and an inferred scope, localization keys, sprite and sound ids, and the list of file paths. It also reads enum members that the rules define.
- Only the scripted-definition scope is computed from a script body. Everything else is a name read from a file.
- The SDK checks every emitted string with a "chokepoint". The chokepoint lets ids, names, and paths through. It blocks script bodies, text, and asset data.
- The local game is version 4.6.1. The SDK output is pinned to 4.4.6. The numbers below mix both. Each number says which.
- A direct read of the data costs about 2,900 files and about 59 MB of text. No parse time is recorded in any file that I found.

## 1. Data categories

"Check" names the compiler check from the map's "Base checks" list that needs the data. That mapping is mine, not the SDK's.

| Category | What it is | Check that needs it | Where in the installation | How the SDK extracts it |
|---|---|---|---|---|
| Content ids | Top-level keys (or a name field) of definitions, for 44 registries (31,280 ids in 4.4.6) | Checked references | `common/<registry dir>/**/*.txt` for most. Some are in `interface/` (`.gfx`), `gfx/` (`.asset`, `.gfx`), and `sound/`. | Parse each file. The registry directory, the id keyword, and the extension come from the cwtools `type[...]` rules. `SDK/packages/codegen-vanilla/src/read-ids.ts`, `resolve.ts`, `manifest.ts`; count in `SDK/packages/stellaris-ids/PROVENANCE.md` lines 76-81 |
| Event ids, scope, kind | Full id of each event (9,995 events, 114 namespaces in 4.4.6) | Checked references; event scope contracts | `events/**/*.txt` | The id is the event's full `id` field. A file's `namespace =` line is not trusted. Scope and kind come from the event key (for example `country_event`) through `events.cwt`, not from the event body. Generic `event = {}` has no scope (139 events). `SDK/packages/codegen-vanilla/README.md` lines 117-128; `read-events.ts`; `PROVENANCE.md` lines 135-137 |
| Scripted trigger and effect names with parameters | 1,618 triggers (86 with parameters), 1,657 effects (382 with parameters) in 4.4.6 | Parameter checks; scope checks | `common/scripted_triggers/`, `common/scripted_effects/` | Parse the file. Keep the name and the `$PARAM$` names. Work out required or optional from the body (see section 2). Defaults and bodies are dropped. `SDK/packages/codegen-vanilla/src/read-scripted.ts` (header comment); README lines 130-154 |
| Scripted definition scope | The scope a definition is legal in | Scope checks | Computed from the body plus `.cwt` rule data | `infer-scopes.ts` (section 2) |
| Localization keys | 149,217 keys from 231 files in 4.4.6 | Checked references (localization next to the definition) | `localisation/english/*.yml` only | Match a line prefix up to the colon. The value is never captured. `SDK/packages/codegen-vanilla/src/read-localization.ts` lines 1-45; `PROVENANCE.md` lines 81-98 |
| Sprite and sound ids | Sprite types, sounds, sound effects, meshes, particles | Checked references (asset references are a later ticket) | Sprites: `interface/*.gfx` (flat). Meshes: `gfx/models/` (deep). Sounds: `sound/` (nested directories). | Same id reader as content ids. `manifest.ts` lines 82-131 |
| Complex enum members | Values that the rules declare as enums made from files (29 enum modules, for example `component_tag`, `scrollbar_type`) | Field validation | Directories named in each `complex_enum[...]` in the `.cwt` rules | `read-complex-enums.ts`; output in `SDK/packages/stellaris-ids/src/enums/` |
| Resources | Strategic resource keys | Checked references | `common/strategic_resources/` | Explicit row in `manifest.ts` (header, lines 1-14) |
| Path inventory | Names of every file the installation occupies, including names inside DLC archives | Vanilla patching (map, "Not yet specified") | The whole installation. DLC names come from each archive's central directory. | `scanInstallPaths` in the SDK. `PROVENANCE.md` lines 12-19 |

Notes:

- Rule data (scope sets for each key, event kinds, registry directories) does not come from the installation. It comes from the cwtools config. `SDK/packages/codegen-vanilla/README.md` lines 48-56.
- The generator also hashes the files it read (SHA-256), as evidence of which build was read. `SDK/packages/codegen-vanilla/src/read-facts.ts` (`evidenceHash`, `installEvidenceInputs`).

## 2. Scope inference for scripted triggers and effects

Source: `SDK/packages/codegen-vanilla/src/infer-scopes.ts` (header comment, lines 1-45) and README lines 156-167.

- The method reads the body of each definition. It finds each key that the rules know. It takes the scopes that the cwtools rules declare for those keys. It intersects those scope sets.
- `OR` unions its arms. `AND`, `NOT`, `NOR`, `NAND`, `hidden_trigger`, `hidden_effect` intersect. These two sets are `INTERSECTING` and `UNIONING` in the file.
- A key inside a pushed scope (for example inside `owner = { ... }`) does not constrain the caller. Only the link or iterator key constrains it.
- Content of a `[[FLAG] ... ]` region adds nothing. Keys in the form `$PARAM$`, caller-relative words (`this`, `root`, `from`, `prev`), and keys the rules do not cover also add nothing.
- If the result is empty, the scope becomes "universal" (legal everywhere). An unreadable body also becomes universal. A call cycle gives universal for the re-entered definition, and results from a broken cycle are not cached.
- A definition that calls another scripted definition uses that definition's inferred scope (memo and `active` set in the `Walker` class).
- Measured result for 4.4.6: 90% of scripted triggers and 63% of scripted effects get a narrower scope than universal (comment in `infer-scopes.ts`).
- Check of the method: `SDK/packages/codegen-vanilla/tests/callsites.test.ts` compares emitted scopes with 4,860 direct call sites in events with known scope. It reaches 894 of 3,275 definitions (27%) and finds no contradiction. It leaves 81% of narrowed trigger claims and 66% of narrowed effect claims unchecked. The test needs a real installation. `SDK/packages/stellaris-ids/AGENTS.md` lines 45-47.
- Optionality of parameters: the generator enumerates consistent caller choices for `[[FLAG]]` and `[[!FLAG]]` regions. A parameter is required if some reached site has no default. All 3,275 definitions in 4.4.6 collapse to one flat shape. `read-scripted.ts` header; README lines 135-154.
- Event scope is not inferred. It comes from the event key through `events.cwt` (`PROVENANCE.md` lines 135-137).

## 3. Known gaps

- Scope inference: 10% of triggers and 37% of effects stay universal (from the 90% and 63% figures above). A drop in this share makes types weaker without a build error (`SDK/packages/stellaris-ids/AGENTS.md` lines 15-20).
- Scope inference: the call-site test cannot see calls from clause-bearing effect rules, so those definitions need manual review (`infer-scopes.ts` header).
- Scope inference: the event-body walk reaches only 27% of definitions, so most narrowed claims have no test against vanilla use (same place).
- Scope inference: a body with a region that opens or closes a brace (`param-text` item) is treated as unreadable and gives no narrowing (`infer-scopes.ts`, `walkBody`).
- Call shapes: a region with no negated twin would produce a union of call shapes. No vanilla definition has this shape today (`SDK/packages/stellaris-ids/README.md` lines 133-136).
- Events: 139 generic `event = {}` events have no scope contract (`PROVENANCE.md` lines 78-80).
- Localization: only `localisation/english` is read. The launcher folders `pdx_launcher/` and `pdx_online_assets/` are left out on purpose (`PROVENANCE.md` lines 84-89). A line shape that the reader does not know is counted as `unparsedLines` and recorded as an extraction gap (`read-localization.ts`).
- Extraction gaps: a file in an exact inventory (complex enums, localization) that no reader could read is an "extraction gap". Emission refuses while any gap is open (`SDK/packages/codegen-vanilla/src/extraction-gap.ts`). A file that cannot hold a member (for example `interface/credits.txt`) is not a gap (README lines 67-73).
- Parser repairs: shipped files that have malformed syntax are fixed by the parser and counted per registry. They are not errors (`CONTEXT.md`, "Parser repair").
- The path inventory and localization output do not cover mods or other mods' ids. Only the one installation is read.
- The id reader skips an anonymous repeated registry. Such a registry gives no ids (`read-ids.ts`, comment on the three layouts).
- A registry directory that does not exist in an installation is reported, not thrown. This is how a stale path shows after a game update (`read-ids.ts` header).
- Version check: the generator needs `launcher-settings.json` with `rawVersion`. It also needs the game's `major.minor` to match the cwtools documentation evidence (`SDK/packages/codegen-vanilla/README.md` lines 24-27; `read-facts.ts` `assertCompatible`). Local check: `GAME/launcher-settings.json` has `rawVersion: v4.6.1`. The SDK pin is 4.4.6 and the vendored docs are `v4.4.1`.

## 4. Cost of a direct read

### Runtime read in the SDK today

- `stellaris.load()` is in `SDK/packages/sdk/src/installation/vanilla/load.ts`. It finds the installation, reads `launcher-settings.json`, scans all paths, and parses a small slice: `common/scripted_variables` and four registries (`technology`, `building`, `ascension_perk_category`, `megastructure`) from `PARSED_REGISTRIES` in `parse.ts` lines 100-115. The header says "the workload is ~65 files".
- Its use: the SDK patches or overrides a vanilla definition from parsed vanilla data (`patch.ts`, `override-plan.ts`, `override-rules.ts`), and checks mod paths against the live path scan.
- Parse cache: `cache.ts` is content-addressed. The key is a hash of every path and its content hash. A hit skips the parse. The cache is optional and the default is `node_modules/.cache/pdx-ts-sdk`. The header of `cache.ts` says that at the current scope the saving is "milliseconds".
- Discovery order: explicit option, then `STELLARIS_PATH`, then the Steam default for the platform. A folder must contain `common/technology` (`SDK/packages/sdk/src/installation/installation/locate.ts` lines 1-9). The Steam defaults are in `SDK/packages/codegen-vanilla/src/verified-build.ts` lines 70-90.
- The codegen reads much more than the runtime loader. It reads all registries, events, scripted files, enums, localization, and paths.

### Size of the local installation (4.6.1)

Counted with `find` and `stat` on the local installation. Read only.

| Folder | Files | Bytes | Notes |
|---|---|---|---|
| `common/` | 2,185 | 24,908,676 | 2,178 are `.txt`. 173 top-level subfolders. |
| `events/` | 173 | 12,796,478 | All `.txt`. |
| `localisation/english/` | 234 | 16,022,613 | All `.yml`. |
| `interface/` | 326 | 5,049,393 | 132 `.gfx`, 181 `.gui`, 12 `.txt`. |
| Total of the four | 2,918 | 58,777,160 | about 59 MB |

Parts of `common/`: `scripted_triggers/` 38 files, 565,337 bytes. `scripted_effects/` 44 files, 1,976,474 bytes. `technology/` 36 files, 544,657 bytes. `scripted_variables/` 24 files, 139,611 bytes.

Other folders that the SDK reads for ids or paths: `gfx/` has 1,460 `.asset` files. `sound/` has 7,144 files and 8.6 GB (mostly audio). A path scan names files and does not read their bytes (`PROVENANCE.md` lines 12-19). There are 33 entries in `dlc/`.

Generated output in the SDK for 4.4.6 (`SDK/packages/stellaris-ids/src`, measured with `du`): 15 MB in total. `localization-keys.ts` 4.3 MB, `paths.ts` 2.7 MB (44,023 lines), `registries/` 5.0 MB, `events/` 1.1 MB, `gfx-ids.ts` 568 KB, `triggers.ts` 272 KB, `effects.ts` 260 KB.

### Parse time

- `RS/README.md` lines 73-78 describe a benchmark, `RS/tools/jomini-bench`. It times `parse_tape`, `parse`, and the jomini `TextTape` over the `.txt` files under `common/` and `events/`. It prints the fastest of 20 passes. The source is `RS/tools/jomini-bench/src/main.rs`.
- `RS/VERIFICATION.md` records parser agreement (2,058 installed `common/**/*.txt` inputs agree with the TypeScript parser). It records no timing.
- No file in either repository records a time or a throughput number. I did not run the benchmark.
- The parser takes UTF-8 strings. It does no file I/O (`RS/README.md` lines 3-5). Reading the files is the caller's job.
- Localization files are `.yml`, not PDXScript. The parser does not read them. The SDK uses a line matcher for them.

## 5. Redistribution facts

These are statements from the SDK documents. This section gives no legal opinion.

- What is published: ids, definition names, scripted trigger and effect names with `$PARAM$` lists, event ids and namespaces, sprite and sound names, resource keys, event scope and kind, the scope each scripted definition is legal in, install paths (names only), and localization keys (names only). (`SDK/packages/stellaris-ids/PROVENANCE.md` lines 107-120; `SDK/packages/stellaris-ids/AGENTS.md` lines 31-37.)
- What is not published: script bodies, localized text, descriptions, default parameter values, asset data. For paths: no contents, sizes, or hashes. (`PROVENANCE.md` lines 116-120; `SDK/packages/codegen-vanilla/README.md` lines 75-76.)
- Stated basis in the documents: "It answers 'does this id exist and what does it need,' never 'what does it do' or 'what does it say.'" and "Nothing this package emits could substitute for owning the game" (`PROVENANCE.md` lines 140-142). The package also states a trademark notice and that it is unofficial (`PROVENANCE.md` lines 144-148).
- The scope is derived from a body, but only the scope name (from cwtools `scopes.cwt`, "upstream rule data rather than anything Paradox ships") is kept. The body is dropped in the function that read it (`PROVENANCE.md` lines 129-138).
- The localization line is the thinnest point. The key and the text are on one line. The reader stops at the colon. A test pins the output file to one quoted key per line (`PROVENANCE.md` lines 122-127; `SDK/packages/codegen-vanilla/tests/licensing.test.ts`).
- The chokepoint: `assertVanillaIdentifier`, `assertVanillaPath`, and `assertVanillaModuleStem` in `SDK/packages/codegen-vanilla/src/emit.ts` (lines 72, 136, 209). Each rejects a string that is too long, has forbidden characters, has too many spaces, or "reads as a script assignment or comparison". The stem gate also blocks separators, drive letters, leading or trailing dots, and Windows reserved names. A string that passes is the only way to reach an emitter (README lines 179-210).
- Enforcement: the licensing test includes a negative control (a localisation sentence, a line of script, and a poisoned fixture install) that must fail to generate. It also checks every string literal in the output, every module specifier, and that only six files carry runtime code (`licensing.test.ts` header). Bodies for scope inference stay inside `VanillaBuildFacts` and cannot reach an emitter (README lines 206-207).
- The documents call the boundary an "enforced architecture boundary, not a review convention" (README lines 198-199).
- ADR-0003 says the chokepoint exists "because 'we only emit identifiers' is a claim that has to survive contributors who did not read this file" (`SDK/docs/adr/0003-install-derived-split-from-rules-derived.md`). ADR-0006 says a licensing objection that forces an unpublish is "real and is consciously accepted", and that the audited chokepoint is the defense (`SDK/docs/adr/0006-stellaris-ids-is-a-hard-dependency.md`).
- The generator is private and is never published. Only the generated package is public (README lines 9-10). The generator needs a commercial installation, so it runs on maintainer machines, not in CI (README lines 40-41).
- `RS/VERIFICATION.md` line 16: no game files are in Git.
- Package version rule: `<game version>-r.<n>`, for example `4.4.6-r.6` (`SDK/packages/stellaris-ids/package.json`). Consumers install with `>=4.4.6-0 <4.4.6` so that one range maps to one game build. The SDK compares the installed game version with the package pin and throws `VanillaPackageMismatchError` on a mismatch (`SDK/packages/stellaris-ids/README.md` lines 166-174; `PROVENANCE.md` lines 30-70).

### Where this leaves a compiler (facts only)

- A compiler that reads the installation at run time on the user's machine does not redistribute anything. The SDK's own runtime loader does this for its small slice (`load.ts`).
- A compiler that ships pre-extracted tables could reuse the SDK's boundary. The SDK's tables are TypeScript, 15 MB, and tied to one game build per package version.

## Facts not found

- Parse times and throughput for `pdxscript-rs`. The benchmark exists but no result is saved. I did not run it.
- Time to read and parse the whole 59 MB set, or the time that the SDK generator takes. No report or log in the repository states it.
- A count of the registries and ids for 4.6.1. The SDK output is for 4.4.6. The local installation is 4.6.1 and was not extracted.
- Any statement from Paradox (license, EULA, modding policy) in the SDK documents. The documents give the SDK's own boundary and rationale only. I found no cited legal source.
- Whether a pre-extracted table could be hosted by a Rust tool. No document discusses it.
- The installation size of `dlc/` content, and which DLC files hold ids that the path scan reads.
- How cwtools-based scope facts (`loadScopeFacts`) are built beyond the files `triggers.log`, `effects.log`, `scopes.log` (`read-facts.ts` `docs` evidence). I did not read `codegen-cwt`.
