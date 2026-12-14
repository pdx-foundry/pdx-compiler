# Build-time generation

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 04, 08
Map: [Augmented PDXScript](../map.md)

## Question

Does the first version of the language have a build-time generation layer, and if it does, what is in it?

In the pdx-ts SDK, TypeScript itself does this work: loops that make a family of definitions, helper functions, data tables, and build variants. The new language has no host language, so each of these needs a deliberate decision. "None in the first version" is a permitted result.

Decide:

- Which cases must be possible: a ladder of related definitions, a cross-product from a table, shared constants and calculations, build variants (for example a debug build).
- For each case, if a native PDXScript mechanism is sufficient.
- If a layer is added: its form (macros with parameters, a `for` construct over a list, compile-time constants and math), and how the author sees the difference between "runs at build time" and "runs in the game".
- How generated definitions get their ids and their text.
- How the language server shows generated content (go to definition, errors inside a macro).

Inputs: [What PDXScript already provides for reuse and generation](04-what-pdxscript-already-provides-for-reuse-and-generation.md), [How a feature looks in the augmented language](08-how-a-feature-looks-in-the-augmented-language.md), and the SDK guide `guides/advantages-of-typescript.mdx`.

## Answer

Include build-time generation in the first release. Use PDXScript macros, ordered iteration, conditional compilation and bounded recursion. Native inline scripts reuse a body but need a call per instance. Native constants and inline math cover simple costs. The compiler can generate a family of definitions, compute their names and select a build variant.

### Writing a macro

Declare a macro with `macro`. A trailing `!` marks a compiler operation. Write the script to generate directly in the body. A call expands in place in the calling module. Ordinary `inline_script = ...` still runs at game load. Ordinary triggers, effects and `if` keep their game meaning.

- [Eleven Seconds Early](../echo.pdx) uses `study! = tech_echo_1` to share part of an option. The labeled call `tech_echo: ladder! = { ... }` binds `$ID` to `tech_echo`. Each call defines `!{$ID}_!{$level}` and passes that id as the next call's prerequisite. With three levels and a base cost of 2000, the costs are 2000, 4000 and 6000. The first prerequisite is `tech_space_science_1`. Later levels require `tech_echo_1` and `tech_echo_2` respectively. Recursion has a maximum call depth.
- [A Signal in the Dust](../mapped-event-options.pdx) passes a trigger and a block of options. Each `for!` iteration copies the trigger into one option. Stellaris evaluates it during play. The label and option key give each translation a stable key even if the author reorders the options.
- [Research grants](../research-grants.pdx) pairs every program with every grant. Nested loops preserve source order, including repeated keys. Adding a third grant to two programs changes four options to six.

### Types, ids and text

Parameter types are optional. Infer missing types from use where possible. The same call works with `study($tech)` and `study($tech: technology)`. An annotation such as `entries<technology, string>` checks each key as a technology and each value as a string. Collect all generated definitions in the selected build before checking references, including forward references from hand-written script.

In a localization field, a string supplies inline text. A token or `localization_key` refers to an existing key. Apply the usual [localization rules](15-localization-next-to-the-definition.md).

### Build settings and editor behavior

- Each author-named `[build.<name>]` table in `pdx.toml` introduces a read-only record named `<name>`. For example, `[build.config]` can supply `$config.base_cost`, and `[build.feature_flags]` can supply `$feature_flags.debug_events`. Infer field types from the TOML defaults. Report unknown fields and same-scope name collisions. The compiler and editor use the same defaults and explicit overrides.
- Check names, fields, and types in both branches of an `if!`. Check the existence of generated game ids against the selected build. An event and its on-action entry can both be debug-only.
- Go to definition on a generated id opens the macro call that produced it. Offer the definition in the macro body as a second target and show the iteration value or recursive arguments. For a bad input, mark the argument or table cell the author can fix and link to its use. For a mistake in the macro body, mark the source once across expansions.

### Remaining decisions

Start with [Macro declarations and invocation](41-inline-script-declarations-and-invocation.md) and [Iteration and conditional compilation](42-iteration-and-conditional-compilation.md), then combine them in [Build-time syntax and expansion rules](29-build-time-syntax-and-expansion-rules.md). Follow with [Optional types and type inference](30-optional-types-and-type-inference.md), [Build-time arithmetic and token construction](31-build-time-arithmetic-and-token-construction.md), [Script blocks as macro arguments](40-script-blocks-as-template-arguments.md) and [Recursive expansion and execution limits](43-recursive-expansion-and-execution-limits.md).
