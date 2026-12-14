# Existing editor tools: CWTools and Paradox Language Support

Ticket: [How CWTools and Paradox Language Support work today](https://linear.app/yeager-j/issue/PDX-5/how-cwtools-and-paradox-language-support-work-today)

Research date: 2026-12-03. Web access worked. All facts below come from primary sources (the tools' source code, manifests, release lists, and issue trackers). Each fact has a source. The section "Analysis" is reasoning, not sourced fact.

Short names used here:

- **CWTools**: the F# library `cwtools/cwtools`, the language server in `cwtools/cwtools-vscode`, and the VS Code extension `tboby.cwtools-vscode`.
- **PLS**: Paradox Language Support, the JetBrains plugin. It is now called "Paradox Chronicle" (plugin id `icu.windea.pls`).

Source shorthand: `cwv:` = `https://github.com/cwtools/cwtools-vscode` (branch `main`). `pls:` = `https://github.com/DragonKnightOfBreeze/Paradox-Language-Support` (branch `master`).

## 1. Feature comparison

| Feature | CWTools (VS Code) | PLS (JetBrains) |
|---|---|---|
| Protocol | Language Server Protocol. A .NET server over stdio. Source: `cwv:client/extension/extension.ts` (`serverOptions`, `TransportKind.stdio`). | No LSP. It uses the IntelliJ Platform program tree. Source: `pls:README.md` ("rather than LSP"). |
| Editors | VS Code only (the extension). An open request asks for Visual Studio: `cwv` issue #106. | JetBrains IDEs only. "does not work with VSCode or other text editors, and there are no relevant development plans". Source: `pls:README.md`, "Known Limitations". |
| Syntax errors | Yes. Source: `cwv:release/README.md`. | Yes (own parser). Source: `pls:README.md`. |
| Diagnostics from rules | Yes: effect/trigger existence, scope checks, scripted effect usage, weights, event targets saved before use, referenced sprites and files exist. Source: `cwv:release/README.md`. | Yes, as code inspections that the user can switch on or off. Source: `pls:docs/en/quick-start.md` ("Code Inspection"). |
| Completion | Yes, with descriptions. Source: `cwv:release/README.md`; `cwv:src/Main/Program.fs` (`member this.Completion`). | Yes (four completion contributors in `chronicle-lang.xml`, `chronicle-script.xml`, `chronicle-localisation.xml`). |
| Hover | Yes: localisation, documentation, scope at the position. Source: `cwv:release/README.md`. | Yes: quick documentation and inlay hints (scopes, parameters, localisation text, images). Source: `pls:README.md`. |
| Go to definition, find references | Yes. Source: `cwv:release/README.md`; `cwv:src/Main/Program.fs` (`GotoDefinition`, `FindReferences`). | Yes, with more targets (definitions, localisations, related images, related configs). Source: `pls:README.md`. |
| Document symbols | Yes. Source: `cwv:src/Main/Program.fs` (`DocumentSymbols`). | Yes (IDE structure and search everywhere). Source: `pls:README.md`. |
| Rename | No. `member this.Rename(_: RenameParams) = TODO()`. Source: `cwv:src/Main/Program.fs`. | Yes ("code refactoring"; one `refactoringSupport` and five `renameInputValidator` entries in the plugin files). Source: `pls:README.md`; `pls:src/main/resources/META-INF/chronicle-lang.xml`. |
| Formatting | Whole-document only. It re-prints the parsed file. Range and on-type formatting are `TODO()`. It skips `.gui` and `.yml`. The user setting for indentation is ignored (`cwv` issue #142). Source: `cwv:src/Main/Program.fs` (`DocumentFormatting`). | A formatter is registered for script and localisation languages. Source: `pls:src/main/resources/META-INF/chronicle-script.xml`, `chronicle-localisation.xml`. Details not checked. |
| Localisation support | Checks that required keys exist. A code action generates `.yml` entries for missing keys (`genlocall`). Source: `cwv:release/README.md`; `cwv:src/Main/Program.fs`. Known problem: non-English keys are always reported as missing (`cwv` issue #133). | Own localisation language and parser for `.yml`. Source: `pls:src/main/resources/META-INF/chronicle-localisation.xml`. |
| Other | Graph views (events, missions), a "loaded files" explorer, `cwtools.errors.vanilla` switch. Source: `cwv:release/package.json` (commands `showGraph`, etc.). | CSV language, DDS and TGA image preview, call and definition hierarchy, diagrams, image converters, Tiger integration, preliminary AI translation. Source: `pls:README.md`. |
| Games | Stellaris, HOI4, EU4, CK2, CK3, Imperator, Vic2, Vic3, EU5. Stellaris and HOI4 are the main targets. Source: `cwv:release/package.json` (languages). | Stellaris, Vic3, EU5, and HOI4 are "actively maintained". Other games "may be rather incomplete or out of date". Source: `pls:README.md`. |
| Rule data | Community cwtools config, cloned with git into the extension folder. | Built-in copy of the cwtools config (own forks), with its own extensions to the syntax. Source: `pls:cwt/README.md`; `pls:README.md`. |
| License | MIT. Source: `cwv:LICENSE.md`, and `package.json` field `license`. Library: MIT (GitHub licence field for `cwtools/cwtools`). | GPL-3.0. Source: `pls:LICENSE`. |
| Installs | 146,669 installs, rating 4.5 from 20 ratings (Marketplace API, read 2026-12-03). Page: `https://marketplace.visualstudio.com/items?itemName=tboby.cwtools-vscode`. | 34,657 downloads (JetBrains API `https://plugins.jetbrains.com/api/plugins/16825`, read 2026-12-03). No rating is returned. |

### Maintenance state

| Item | CWTools | PLS |
|---|---|---|
| Last release | Extension 0.10.31, 2025-10-04 (`gh api repos/cwtools/cwtools-vscode/releases`; the Marketplace API gives `lastUpdated` 2025-10-04). Library 0.6.0-alpha, 2025-09-14 (`gh api repos/cwtools/cwtools/releases`). | v3.1.0, 2026-11-30 (`gh api repos/DragonKnightOfBreeze/Paradox-Language-Support/releases`; JetBrains update list gives 3.1.0 with IDE build 263.0 or newer). |
| Release rate | Extension: 12 GitHub releases in total. Five in 2023-12, one in 2024-03, one in 2025-07, four in 2025-09, one in 2025-10. None since. | 49 releases (stable and `-dev`) from 2025-09 to 2026-11, so about three or four per month. Releases in 2026-11: six. |
| Last commit | Library: 2025-12-08. Extension: 2025-12-08. (`gh api repos/<repo>/commits`.) The GitHub `pushed_at` fields are later (library 2026-06-30, extension 2026-02-14), so some push went to a branch. The Stellaris config repo was pushed on 2026-06-11. | Pushed on 2026-12-03 (the research date). |
| Open issues | Extension 68, library 46 (GitHub API `open_issues_count` was 68 and 46 at read time). | 22. |
| Sign of lag | `cwv` issue #165 "support stellaris 4.4 syntax" (opened 2026-08-05) is still open. | Issue list shows mostly Vic3, CK3, and EU4 items for Stellaris-adjacent games. |

Release counts come from the GitHub releases lists. The "49" includes `-dev` pre-releases.

## 2. File claims and folder detection

### CWTools

- **File extensions.** Every game language id claims `txt`, `gui`, `gfx`, `asset`, `cwt`. Some also claim `sfx` and `map`. The generic `paradox` language claims `txt`, `gui`, `gfx`, `sfx`, `asset`, `cwt`. Source: `cwv:release/package.json`, `contributes.languages`.
- **Stellaris path patterns.** `**/stellaris*/**/*.txt`, `.gui`, `.gfx`, `.asset`. A file gets the `stellaris` language id only if some parent folder name starts with `stellaris`. Same source.
- **Language ids shown to the user.** Aliases are `""`, `paradox`, `pdxscript`. Same source.
- **Activation.** `package.json` has no `activationEvents` field. The entry point is `./bin/client/extension/extension.js`. Source: `cwv:release/package.json`. (From memory, not verified in the VS Code docs: VS Code derives `onLanguage` activation from `contributes.languages`.)
- **Which documents the server serves.** The client `documentSelector` is: language ids `paradox`, `yaml`, `stellaris`, `hoi4`, `eu4`, `ck2`, `imperator`, `vic2`, `vic3`, `ck3`, `eu5`, scheme `file`. Source: `cwv:client/extension/extension.ts`. So CWTools also attaches to every YAML file on disk.
- **Picking the game.** It reads the language id of the active editor. If that is not a known game, it takes the first `*.txt` file in the workspace and reads that file's language id. If that fails, it uses `paradox`. Source: `cwv:client/extension/extension.ts` (`getLanguageIdFallback`).
- **Mod folder.** The README says: open the mod folder directly, and it "should be within a folder containing the game name" (example path `...\Paradox Interactive\Stellaris\mod\your_mod`). Source: `cwv:release/README.md`. A user report says a mod folder that was not recognised worked after the user moved it (`cwv` issue #73). The extension does not read `descriptor.mod` (no hit in `Program.fs` or `GameLoader.fs`).
- **Several mods.** Use a VS Code multi-root workspace. CWTools then loads all folders with "correct mod load order". Source: `cwv:release/README.md`. The server also adds `dlc` and `integrated_dlc` sub-folders. Source: `cwv:src/Main/GameLoader.fs` (`getRootDirectories`).
- **File watchers.** The client watches `**/{events,common,map,map_data,prescripted_countries,flags,decisions,missions}/**/*.txt`, plus `.gui`, `.gfx`, `.sfx`, `.asset` under their folders, and `.yml` under `localisation`, `localisation_synced`, `localization`. Source: `cwv:client/extension/extension.ts`.

### PLS

- **File types.** The script file type is registered by file name `descriptor.mod` only. Localisation and CSV file types are registered without extensions. Source: `pls:src/main/resources/META-INF/chronicle-script.xml`, `chronicle-localisation.xml`, `chronicle-csv.xml`. The CWT type claims `cwt`. Source: `chronicle-cwt.xml`.
- **How it claims `.txt`.** A `fileTypeOverrider` with `order="first"` decides the file type at run time. Source: `pls:src/main/resources/META-INF/chronicle-lang.xml`. The overrider maps by extension (script: `txt`, `gfx`, `gui`, `asset`, `font`, `lines`, `dlc`, `settings`, `map`, `heightmap`; localisation: `yml`; CSV: `csv`) and by the path relative to a detected root. Source: `pls:src/main/kotlin/icu/windea/pls/lang/ParadoxFileTypeOverrider.kt`; `pls:src/main/kotlin/icu/windea/pls/model/ParadoxFileGroup.kt`; `pls:src/main/kotlin/icu/windea/pls/model/constants/ChronicleConstants.kt`.
- **Mod detection.** The user opens the mod folder, opens `descriptor.mod` (or `.metadata/metadata.json` for Vic3 and EU5), and sets game type, game directory, and mod dependencies in a dialog. Source: `pls:README.md`, "Usage Steps". Root providers look for `descriptor.mod` or `.metadata/metadata.json`. Source: `pls:src/main/kotlin/icu/windea/pls/ep/analysis/ParadoxRootMetadataProviders.Mod.kt`.
- **Game folder detection.** Providers look for `launcher-settings.json` in the root or in a `launcher` sub-folder. For CK2, CK3, EU5, Imperator, Vic2, Vic3 they also look for the game executable. Source: `pls:src/main/kotlin/icu/windea/pls/ep/analysis/ParadoxRootMetadataProviders.Game.kt`. The README says the plugin "automatically detects game directories and mod directories". Source: `pls:README.md`.
- **Mod settings are kept per IDE, not in the mod folder.** The settings live in the IDE's `paradox-language-support.xml` options file. Source: `pls:docs/en/quick-start.md`, "Troubleshooting"; `pls:src/main/kotlin/icu/windea/pls/lang/roots/ParadoxLibraryService.kt` (reads `ChronicleProfilesSettings`).

## 3. How each reads vanilla files and applies the rules

### CWTools

- **Vanilla cache.** On first use the server asks for the vanilla folder (client dialog "Please select the vanilla installation folder", setting `cwtools.cache.stellaris`). Source: `cwv:client/extension/extension.ts`.
- **What the cache is.** The server parses vanilla files and writes a binary file `stl.cwb` one level above the rules folder, inside the extension folder. On later starts it reads the file back (`deserialize`). If the open folder is the vanilla folder, it skips the cache. Source: `cwv:src/Main/Program.fs` (`checkOrSetGameCache`), `cwv:src/Main/GameLoader.fs` (`getCachedFiles`). Command `cacheVanilla` ("Regenerate game vanilla cache file") rebuilds it. Source: `cwv:release/package.nls.json`.
- **Memory.** The maintainer says CWTools "keeps a processed form of every script and localisation file in it's scope in memory", and that the vanilla cache is the minimum, plus the mod. Putting the base game into a workspace can load vanilla again. Source: `cwv` issue #91, comment by `tboby`. Users report 4 to 5 GB (`cwv` issue #91), 5 to 9 GB while idle (`cwv` issue #125), and 11 GB (`cwv` issue #48, version 0.9.5). No figure for a Stellaris-only mod was found.
- **Limits it offers.** `cwtools.maxFileSize` (default 2 MB), `cwtools.ignore_patterns` (default `**/99_README**.txt`), `cwtools.errors.vanilla` (default false). Source: `cwv:release/package.json`.
- **Rules.** On start, the server clones `https://github.com/cwtools/cwtools-stellaris-config` into the extension folder, fetches, then checks out the latest tag (channel `stable`) or hard-resets to `origin/master` (channel `latest`). If the rules changed it asks for a reload. Source: `cwv:src/Main/Git.fs`; `cwv:src/Main/Program.fs` (`setupRulesCaches`); `cwv:client/extension/extension.ts` (`repoPath`). Setting `cwtools.rules_version` defaults to `latest`. A user folder `cwtools.rules_folder` replaces the rules ("manual"). Source: `cwv:release/package.json`; `cwv:release/package.nls.json`.
- **Rule files.** The server loads every `.cwt` (and `.log`) file from the rules folder and finds the script folder list in `folders.cwt`. Source: `cwv:src/Main/GameLoader.fs` (`getConfigFiles`, `getFolderList`).

### PLS

- **Vanilla files as an index.** The game folder (and each dependency mod folder) is added to the IDE as an extra library root. Source: `pls:src/main/kotlin/icu/windea/pls/lang/roots/ParadoxLibraryService.kt`. The IDE then builds its own file-based indexes (definitions, merged index, config symbols, complex enum values). Source: `pls:documents/notes/analysis/performance-profiling.md`, which names `ParadoxMergedIndex`, `ParadoxDefinitionIndex`, `CwtConfigSymbolIndex`, `ParadoxComplexEnumValueIndex`.
- **Cost.** A profiler note on indexing the Stellaris game folder (v3.0.1, 2026-07-28) lists `IndexInfoAwareFileBasedIndex.indexData` at 150.445 s total time, of which `ParadoxMergedIndex.indexData` is 136.368 s. The note calls this the "main performance bottleneck". Source: `pls:documents/notes/analysis/performance-profiling.md`. The note gives "total time" from the IntelliJ Profiler; it does not say if this is wall time or summed thread time, and it gives no machine description. The memory profile note is empty ("skipped"). Source: `pls:documents/notes/analysis/memory-profiling.md`. Users reported freezes and long indexing in closed issues #82, #49, #259 (not read in full).
- **Rules.** Config groups are read in this order: built-in, global local, project local. A file with the same relative path in a later group replaces the earlier file completely. A project folder `.config/` at the project root (default name) holds project rules. Source: `pls:docs/en/config.md`, "Override Strategy". Built-in rules are the own forks `DragonKnightOfBreeze/cwtools-<game>-config`, with the upstream `cwtools/cwtools-<game>-config` listed as "Vanilla". Source: `pls:cwt/README.md`. The CWT syntax is "largely consistent" with CWTools, "with certain improvements and extensions". Source: `pls:README.md`. Changes to local rule files need a manual import. Source: `pls:docs/en/config.md`.
- **Result.** Rule files that use PLS-only syntax may not work in CWTools. This follows from the README line above; no test was run.

## 4. Limits and complaints

CWTools (source: the issue trackers `cwv` and `cwtools/cwtools`, read 2026-12-03):

- Memory growth and leaks: `cwv` #125, #91, #48; library #101.
- Server does not start or does not load the project: `cwv` #153, #116, #112, #111, #82, #72, #73; crash: #159; no diagnostics without telemetry: #167; reload leaves the old client: #168.
- No semantic completion after update (HOI4): `cwv` #163.
- Game version lag: `cwv` #165 (Stellaris 4.4 syntax).
- False positives: `cwv` #151 (CW226 on concepts); library #72, #67 (CW226 on `[?var]` and `[event_target:foo]` in localisation); library #108 (EU4: thousands of false errors for scripted effects with parameters); library #57 (square-bracket parameters).
- Localisation: non-English keys always missing (`cwv` #133); library #85 (colons inside quotes).
- Formatter ignores indentation settings: `cwv` #142; library #106 (format trouble).
- "Breaks syntax highlighting for most languages" in a user with about 40 extensions: `cwv` #93. The author of that report says it also happens with "Paradox Syntax Highlighting" enabled, so this is a general effect of Paradox language ids, not proof of one tool's fault.
- Not implemented: rename, range formatting, on-type formatting (`TODO()` in `Program.fs`).
- Needs the `libcurl3` library on Linux: `cwv` #129.
- The README says the extension "is still in preview, it may not work, it may stop working at any time". Source: `cwv:release/README.md`.

PLS (source: `pls` README and issue tracker, read 2026-12-03):

- IntelliJ only; "no relevant development plans" for VS Code. Source: `pls:README.md`.
- Incomplete support for some advanced constructs: definitions declared in inline scripts in Stellaris are not indexed, and complex localisation commands in Jomini are not supported. Source: `pls:README.md`, "Known Limitations"; `pls` issues #77 and #194.
- Quality depends on the config. "Incomplete or faulty configs may lead to missing features and false positives." Source: `pls:README.md`.
- Conflicting config inspections that the maintainer says to suppress: `pls` #142 (Vic3).
- Settings file corruption that needs a manual delete of `paradox-language-support.xml`: `pls` #53.
- Indexing hangs and freezes in closed issues (#259, #82, #49) and in the author's own notes. Source: `pls:documents/notes/analysis/startup-freeze-thread-dump-1871846717.md` (IDE 2025.2 froze for minutes at start; IDE 2026.2.1 did not).
- Needs a newer IDE: the latest release needs IDE build 263 or newer. Source: JetBrains update list.

## 5. Analysis: a second tool on the same `.txt` files

This section is reasoning from the facts above. It is not sourced fact. Behaviours of VS Code and IntelliJ that are not in the sources above come from memory and are unverified.

**VS Code (two language servers).**

1. CWTools claims `txt` for ten language ids and Stellaris `filenamePatterns`. A new extension that also claims `txt` has two ways to act. (a) It contributes the same language id: then the last or best match decides, and the user may see the wrong grammar. (b) It contributes a new language id: VS Code gives each file only one language id, so one of the two tools loses the file, and the user must set `files.associations`.
2. A language client can attach by `pattern`, not by language id. If the new server uses `**/*.txt`, both servers attach to the same file. Then both send diagnostics, both answer completion and hover, and the user sees duplicate or conflicting messages. CWTools also attaches to all `yaml` documents, so a new tool for localisation files would meet the same problem.
3. Both servers would read the same vanilla files, so memory use adds up. CWTools alone is reported to use several GB (`cwv` #91, #125).
4. Source files in the new language would contain syntax that CWTools does not know. CWTools would report syntax errors on valid new code. The user can only silence them with `cwtools.ignore_patterns` or by disabling CWTools for the workspace.
5. CWTools picks its game from the first `*.txt` file or the active editor (`getLanguageIdFallback`). A folder that contains new-extension files and no `.txt` files could make it choose `paradox`; this was not tested.

**JetBrains (two plugins).**

1. A file has one file type. PLS uses a `fileTypeOverrider` with `order="first"`, so it wins the `.txt` files in a folder that it detects as a mod. Another plugin that also overrides `.txt` has to out-rank PLS or lose. The result depends on plugin order, which the user cannot easily control (unverified).
2. PLS has no LSP link. A new JetBrains plugin that is a thin client of the language server (the design fixed in the map) cannot run beside PLS on the same file type with a clear result. Annotations from both could show on the same text.
3. PLS reads the game folder as an IDE library and builds its own indexes. A second tool would index again.

**What a new file extension avoids.**

- No contest for the file type or language id. Each tool owns its own files.
- No double diagnostics, because neither server is given the other's files.
- No false syntax errors from CWTools or PLS on the added syntax.
- A clean signal for folder and mod detection: the new tool starts on its own extension, not on a guess from a `stellaris*` folder name.

**What a new file extension does not avoid.**

- Both old tools still run on the emitted `.txt` files and on the localisation `.yml` files. Users could still see old-tool diagnostics on the emitted mod. That is correct, because the emitted files are plain PDXScript.
- The old tools do not claim the new extension, so they ignore source files. They do not know ids that exist only in source files. If the emitted files sit in a folder that the old tools scan, their reference checks (for example "required localisation keys are defined") see only the emitted files. This needs a design decision (see "New question for the design").
- Fixed rule: every valid PDXScript file is a valid source file. If the source files keep `.txt`, the superset rule holds but the conflict above comes back. A new extension means a valid PDXScript file must be renamed to be treated as source. This trade-off is for the design, not for this ticket.
- Users who open a plain PDXScript mod are still served by the old tools. The new tool does not have to cover them.

## Facts not found

- Load time and memory use of CWTools for a Stellaris mod with the vanilla cache (only user reports for several games, not Stellaris alone; no maintainer figures).
- Size of `stl.cwb` and the time to build it.
- Whether the Stellaris language id gets attached when the mod folder name has no `stellaris` in the path (the code picks the id from the first `.txt` file, but the path rule decides that id; not tested).
- How VS Code resolves two extensions that both claim `txt` (not read from the VS Code docs; the analysis above uses memory).
- How the JetBrains file type registry resolves two `fileTypeOverrider` entries at `order="first"` (not found in the IntelliJ Platform docs).
- PLS time to index and memory use on a stated machine (the profiling notes lack a machine and the memory note is empty).
- Whether PLS formatter output matches the game's own style, and whether PLS has range formatting (only the registration was seen).
- Full PLS feature list for rename (only the extension points were counted).
- Whether PLS detects a Stellaris game folder by `launcher-settings.json` only (the provider exists; the code for Stellaris-specific rules was not read).
- JetBrains Marketplace rating for PLS (API returned `null`) and the Marketplace page text (the page needs scripts; the API was used).
- Whether CWTools is still under active development (the last commits are 2025-12-08 on `main`; later pushes went to other branches that were not read).
- A direct statement from either maintainer about running next to another tool on the same files.

## New question for the design

Which tool checks the ids that exist only in source files (for example ids minted from the mod prefix)? CWTools and PLS only see the emitted `.txt` files. Open question: should the emitted mod stay free of old-tool false errors, or are users told to point CWTools at the emitted folder?
