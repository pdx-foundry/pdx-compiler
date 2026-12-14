# Language server features for the first version

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 03, 06
Map: [Augmented PDXScript](../map.md)

## Question

Which editor features does the language server give in its first version, and in which order?

Decide, for each feature, if it is in the first version: diagnostics, completion (fields, ids, scopes, modifiers), hover documentation, go to definition, find references, rename of an id, formatting, semantic colors, code actions (quick fixes), inlay hints (for example the current scope), and localization preview.

Use two facts: what users of CWTools and Paradox Language Support have today, and what the two editors can show.

Account for the agreed navigation targets and source diagnostics for generated entries. [Build-time generation](19-build-time-generation.md)

Include the quick fix to download a missing pinned rule revision. [Rule data supply](20-rule-data-supply.md)

Inputs: [How CWTools and Paradox Language Support work today](03-how-cwtools-and-paradox-language-support-work-today.md), and [How VS Code and JetBrains attach to a language server](06-how-vs-code-and-jetbrains-attach-to-a-language-server.md).

## Answer

Ship all five groups in the first release. Build them in this order.

| Order | Features |
|---|---|
| 1 | Live diagnostics and quick fixes for missing pinned revisions |
| 2 | Go to definition, find references, document symbols and workspace symbol search |
| 3 | Completion, hover documentation and localization preview |
| 4 | Semantic colors, scope hints and expansion preview |
| 5 | Rename, other quick fixes and source formatting |

Both existing tools offer diagnostics, completion, hover, navigation and formatting. Paradox Language Support also offers rename. Both target editors can support the standard features. The built-in JetBrains client needs version 2026.1.1 or later for rename. [Editor plugins and life next to existing tools](24-editor-plugins-and-life-next-to-existing-tools.md) covers client choice and packaging.

### Diagnostics and quick fixes

Check unsaved edits. Give the expected and actual values, relevant context and a correction when the evidence supports one. For example, in a ship event that declares `fromfrom = country`, a misplaced effect can report “`set_country_flag` requires country scope. The current scope is ship. `FROMFROM` has country scope.” The author decides which country to affect.

For a bad macro argument or table cell, mark that input and link to its use. Report a shared mistake in a macro body once across expansions. [Build-time generation](19-build-time-generation.md)

Offer an explicit download for a missing [rule pin](20-rule-data-supply.md) or [Stellaris library pin](21-vanilla-data-supply.md). Keep the selected revision. Offer other edits only when the correction is unambiguous, such as correcting a misspelled field or inserting a required field with a known value.

### Navigation and discovery

List symbols in a file and search across the project. Include generated definitions and references from the selected build. In [Eleven Seconds Early](../echo.pdx), Go to Definition on `tech_echo_2` opens the outer `tech_echo: ladder!` call. Offer the definition in the macro body as a second target and show `level = 2`.

When vanilla source is unavailable, open a read-only declaration built from the selected Stellaris library. Show the available kind, scope, signature and other known facts. The library excludes script bodies and localized text.

### Completion and hover

Suggest fields, ids, scopes and modifiers. Filter by the applicable rules, expected type and known scope. If scope is uncertain, retain possible matches and show their requirements. Offer documentation on hover. For a localization key, show the display text when available. Defer simulation of the game's rendering.

### Colors, hints and previews

Enable semantic colors by default. Make current scope hints optional. For a macro call, loop or build-time condition, offer a read-only expansion preview using the selected build settings. The preview shows generated PDXScript without writing a mod.

### Rename and formatting

Rename a game id only when the server can identify and safely edit every affected use in project-owned files. Match by kind. Renaming the country flag `surveyed` leaves the planet flag `surveyed` unchanged. Reject collisions, ambiguous edits, vanilla and dependency definitions, and computed names that cannot be rewritten safely. Explain the refusal. For example, resolving `prefix_$NAME$` at one call does not prove that changing the shared prefix is safe.

Include source formatting. [Source formatting rules](36-source-formatting-rules.md) covers the style and operations.

### Coding agents

Support coding agents as clients of the same standalone language server. Use the Language Server Protocol over standard input and output, discover the project automatically and document harness configurations. Keep the protocol independent of any one harness.

Provide machine-readable diagnostics and access to the same analysis without a running server. See [Command-line analysis queries](34-command-line-analysis-queries.md). Ship an official [Agent authoring skill](35-agent-authoring-skill.md) versioned with the compiler. Defer a dedicated MCP server until a concrete use case requires it.
