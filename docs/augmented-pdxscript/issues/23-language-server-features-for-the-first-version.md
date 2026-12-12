# Language server features for the first version

Type: grilling
Status: open
Blocked by: 03, 06
Map: [Augmented PDXScript](../map.md)

## Question

Which editor features does the language server give in its first version, and in which order?

Decide, for each feature, if it is in the first version: diagnostics, completion (fields, ids, scopes, modifiers), hover documentation, go to definition, find references, rename of an id, formatting, semantic colors, code actions (quick fixes), inlay hints (for example the current scope), and localization preview.

Use two facts: what users of CWTools and Paradox Language Support have today, and what the two editors can show.

Account for the agreed navigation targets and source diagnostics for generated entries. [Build-time generation](19-build-time-generation.md)

Include the quick fix to download a missing pinned rule revision. [Rule data supply](20-rule-data-supply.md)

Inputs: [How CWTools and Paradox Language Support work today](03-how-cwtools-and-paradox-language-support-work-today.md), and [How VS Code and JetBrains attach to a language server](06-how-vs-code-and-jetbrains-attach-to-a-language-server.md).
