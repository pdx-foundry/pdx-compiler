# Changes to the PDXScript parser

Type: grilling
Status: open
Blocked by: 22, 25, 26, 29, 30, 31, 40
Map: [Augmented PDXScript](../map.md)

## Question

Which changes does `pdxscript-rs` need to produce a lossless `rowan` tree in plain and augmented modes? Specify the token and node kinds, how the parser distinguishes added syntax from native script, how consumers locate nodes, and how error recovery preserves later entries. Account for the existing tape and owned tree interfaces.

Show how both modes preserve a native script with comments and how augmented mode handles an unfinished `cost =` followed by `tier = 2`. Include the syntax for macro declarations, calls, loops and conditions.

Distinguish native inline scripts from macro declarations. Preserve native parameters and localization references while parsing `$ID$_$level$`, `$choice.reward$` and `@[ $level$ + 1 ]`. Show recovery for a missing closing delimiter. Keep parsing independent of placement.

Cover [Build-time syntax and expansion rules](29-build-time-syntax-and-expansion-rules.md), [Optional types and type inference](30-optional-types-and-type-inference.md), [Build-time arithmetic and token construction](31-build-time-arithmetic-and-token-construction.md) and [Script blocks as macro arguments](40-script-blocks-as-template-arguments.md).

Inputs include [Engine architecture shared by the compiler and the language server](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md), [Scripted trigger and effect declarations](25-scripted-trigger-and-effect-declarations.md) and [Other mods and external id declarations](26-other-mods-and-external-id-declarations.md).
