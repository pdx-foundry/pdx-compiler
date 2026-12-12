# What PDXScript already provides for reuse and generation

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

Which reuse and generation mechanisms does Stellaris PDXScript have at this time, and which build-time cases of the pdx-ts SDK can they not cover?

List each native mechanism with its rules and limits: scripted triggers and scripted effects with `$PARAM$` substitution, `[[PARAM] ... ]` conditional regions, `inline_script`, `@variables` and `@[ ... ]` inline math, script values, and loop or branch effects such as `while`, `switch`, and `if`. State where each one is permitted (which files and which positions) and what it costs at game time.

Then take the build-time cases from the SDK docs (`guides/advantages-of-typescript.mdx`: a technology ladder made by a loop, a cross-product of event options made from a data table, helper functions for cost and names, build variants from an environment variable). For each case, state if a native mechanism covers it, covers it in part, or cannot cover it.

Sources: the Stellaris modding wiki, vanilla game files from a local installation if one is found, the `pdxscript-rs` grammar document, and the SDK docs and examples.

## Answer

Stellaris PDXScript has no way to make a family of definitions from a rule or a table. Its native tools reuse text and compute small numbers. Details are in the [findings](../research/04-native-reuse-and-generation.md).

- Scripted effects and triggers, and `inline_script`, take `$PARAM$` text parameters. Parameters can build keys and ids. `[[PARAM]]` keeps text only if the caller passed the parameter.
- `@variables` hold constants. `@[ ]` does `+ - * / %` at load, with no power operator.
- Script values, `while`, `switch`, `if`, and `random_list` run in the game on game state. They cannot make definitions.

SDK cases:
- Technology ladder: covers in part. An inline script makes each call short, but the author writes every call and the prerequisite chain by hand.
- Event option cross-product: covers in part. Each option is a hand-written call. No table and no completeness check.
- Cost helper: covers in part, numbers only.
- Display-name helper: cannot cover. Localization files are not PDXScript.
- Build variants from an environment variable: cannot cover.

Not found: game-time cost figures, exact `inline_script` positions, and wiki content (the wiki did not load).
