# Script blocks as macro arguments

Type: grilling
Status: open
Blocked by: 22, 29, 30
Map: [Augmented PDXScript](../map.md)

## Question

How does a macro accept, check and place a script block? Trace `trigger: trigger<country>` through `trigger = $trigger$` in [A Signal in the Dust](../mapped-event-options.pdx). Compare it with the ordered data in `$choice.reward$`.

Specify when substitutions bind, which names are visible, how to forward a block to another macro and where to report a wrong scope when one argument is used twice. Cover empty blocks, repeated keys, bare values and effect blocks. Keep the distinction between [generating and placing script](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md#generating-and-placing-script).
