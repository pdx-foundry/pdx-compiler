# How CWTools and Paradox Language Support work today

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

What do the two existing editor tools for PDXScript do, and where would a new tool conflict with them?

The tools are the CWTools language server with its VS Code extension, and the Paradox Language Support plugin for JetBrains.

Report for each tool: the features it gives (diagnostics, completion, hover, navigation, rename, formatting, localization support), which files it claims (file extensions and folder detection), how it reads vanilla game files (index at startup, cache, time and memory cost), how it applies the cwtools config, its known limits and the complaints of its users, its license, and its maintenance state.

Then state what occurs if a second tool handles the same `.txt` files in the same editor, and what a new file extension would avoid.

## Answer

CWTools (VS Code, MIT, last release 2025-10, slow updates) claims `txt`, `gui`, `gfx`, `asset`, `cwt` for ten game language ids. It also attaches to all YAML files. It picks the game from a `stellaris*` folder name. It caches vanilla files in a `.cwb` file. It keeps all files in memory (reports of 4 to 11 GB). It has no rename. PLS (JetBrains, GPL-3.0, release every few weeks, latest 2026-11-30) is not a language server and will not support VS Code. It claims `.txt` with a first-order file type override inside folders that it detects (`descriptor.mod`, `launcher-settings.json`). It indexes the game folder with the IDE. Both read cwtools config; PLS adds syntax of its own.

Analysis, not sourced fact: a second tool on `.txt` gives duplicate or conflicting messages in VS Code, a lost file type in JetBrains, double memory, and false syntax errors on new syntax. A new extension avoids all of this for source files. It does not stop old tools from checking the emitted `.txt` files.

Findings: [03-existing-editor-tools.md](../research/03-existing-editor-tools.md)
