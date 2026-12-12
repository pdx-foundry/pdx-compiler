# Changes to the PDXScript parser

Type: grilling
Status: open
Blocked by: 22, 25, 26, 29
Map: [Augmented PDXScript](../map.md)

## Question

Which changes does `pdxscript-rs` need to produce a lossless `rowan` tree in plain and augmented modes? Specify the token and node kinds, how the parser distinguishes added syntax from native script, how consumers locate nodes, and how error recovery preserves later entries. Account for the existing tape and owned tree interfaces.

Show how both modes preserve a native script with comments and how augmented mode handles an unfinished `cost =` followed by `tier = 2`. Include the syntax for declarations and build-time expressions.

Inputs include [Engine architecture shared by the compiler and the language server](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md), [Scripted trigger and effect declarations](25-scripted-trigger-and-effect-declarations.md), [Other mods and external id declarations](26-other-mods-and-external-id-declarations.md) and [Build-time expression grammar](29-build-time-expression-grammar.md).
