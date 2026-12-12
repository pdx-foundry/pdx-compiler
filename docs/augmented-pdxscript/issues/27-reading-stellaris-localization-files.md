# Reading Stellaris localization files

Type: grilling
Status: open
Blocked by: 15
Map: [Augmented PDXScript](../map.md)

## Question

How do the compiler and language server read hand-written Stellaris localization files from the mod, its dependencies, and the game?

Decide where the reader belongs, which file forms it accepts, and how it reports and recovers from malformed entries. The reader must identify the key, language, localization layer, text, and source location so the tools can find translations and point to conflicting entries.

Input: [Localization next to the definition](15-localization-next-to-the-definition.md).
