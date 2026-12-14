# Build-time syntax and expansion rules

Type: grilling
Status: open
Blocked by: 19, 41, 42
Map: [Augmented PDXScript](../map.md)

## Question

Where can each build-time form appear, and in what order does the compiler expand nested forms? Combine [Macro declarations and invocation](41-inline-script-declarations-and-invocation.md) and [Iteration and conditional compilation](42-iteration-and-conditional-compilation.md) into a grammar for module items, block entries and lists of bare values. Specify delimiters, comments and how an author writes a literal that resembles a substitution.

## Agreed starting point

Use [Build-time generation](19-build-time-generation.md). Write script directly in macro bodies. Distinguish `macro study(tech: technology)` from native `inline_script = ...`. Calls, loops and conditions carry a trailing `!`. Parameter annotations are optional. Recursive calls are allowed.

Trace `$ID$_$level$`, `"$name$ $level$"` and the localization reference `$tech_space_science_1$` in [Eleven Seconds Early](../echo.pdx). Distinguish bound names, missing names, native parameters and localization substitutions. Show when `config.base_cost` is a setting and when a dotted token is a game id. Account for `$choice.reward$` and nested type arguments in [A Signal in the Dust](../mapped-event-options.pdx). Leave arithmetic details to [Build-time arithmetic and token construction](31-build-time-arithmetic-and-token-construction.md).
