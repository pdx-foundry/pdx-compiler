# PDXScript fragments as build-time values

Historical draft. See the [current map](../../map.md).

## Question

How much support should the first release provide for storing, passing, returning and inserting PDXScript fragments? Use the distinction between a single value and a sequence of script items from [Build-time type rules](30-build-time-type-rules.md).

Trace a helper that constructs a requirement from a technology parameter. Can a caller reuse it in two different scopes? Decide when substitutions are evaluated, which names are visible, where the checker validates the placed script and which source locations it reports for an invalid use. Cover empty fragments, lists of bare values and a block with repeated keys.

Inputs include [Build-time expression grammar](29-build-time-expression-grammar.md) and [Generating and placing script](../../issues/22-engine-architecture-shared-by-the-compiler-and-the-language-server.md#generating-and-placing-script).
