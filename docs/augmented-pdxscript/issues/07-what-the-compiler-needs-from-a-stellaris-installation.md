# What the compiler needs from a Stellaris installation

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

Which vanilla data do the checks need, how does the pdx-ts SDK get that data today, and what would it cost to read it directly from a Stellaris installation in Rust?

Read `packages/codegen-vanilla` and `packages/stellaris-ids` in the pdx-ts SDK. Report: each category of data that is extracted (content ids for each registry, event ids and their scopes, scripted trigger and effect names with their parameters, localization keys, sprite and sound names), how the scope of a scripted trigger or effect is inferred, where extraction has known gaps, and what the "chokepoint" is that keeps game content out of the published package.

Then estimate the cost of a direct read: the number and total size of the files in question, and the parse time that the `pdxscript-rs` benchmarks or verification notes record.

State the facts about redistribution: what the SDK decided it can publish (ids and signatures) and what it decided it cannot (script bodies, text, assets), and on what basis.

## Answer

The compiler needs these data from an installation: content ids for 44 registries, event ids with scope and kind, scripted trigger and effect names with parameters, localization keys (English only), sprite and sound ids, enum members, and the file path list. The SDK reads all of it with its parser and the cwtools rules, and publishes only names. Only the scope of a scripted definition comes from a body: the SDK intersects the cwtools scopes of the keys in the body. In 4.4.6 this narrows 90% of triggers and 63% of effects. A test against 4,860 vanilla call sites finds no contradiction, but covers only 27% of definitions. The rest stay "universal". A "chokepoint" in the generator blocks bodies, text, and asset data. The SDK documents say the package answers "does this id exist", never "what does it say". They give no legal source. A direct read is 2,918 files and about 59 MB (local game 4.6.1; SDK pin 4.4.6). No parse time is recorded anywhere.

Findings: [../research/07-vanilla-data.md](../research/07-vanilla-data.md)
