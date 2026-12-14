# Build-time type rules

Historical draft. See the [current map](https://linear.app/yeager-j/issue/PDX-1/map-augmented-pdxscript).

## Question

Which types can build-time values have, and how does the checker infer or verify them? Specify the rules for list and record literals, declared record fields, helper parameters and returns, reassignment, TOML settings, and values inserted into script. Cover empty lists, rows with different fields, computed ids, and inline text versus localization keys. Give examples of a valid expression and a source diagnostic for each disputed boundary.

Trace `let id = pdx($(prefix)_$(level));` in [Eleven Seconds Early](echo.pdx). How do `$(id): technology` and `previous = id;` check the token? Show what happens when uses require different kinds or give no constraint. Keep ordinary strings distinct from checked game ids. Function and macro parameters have explicit types.

Reconsider bare game ids in build-time expressions. How does an author distinguish a variable, a literal script token and a sequence of script items? Leave reuse and placement to [PDXScript fragments as build-time values](40-pdxscript-fragments-as-build-time-values.md).

## Agreed so far

`pdx(orbital_lab)` supplies one token. `pdx { orbital_lab }` supplies a fragment with one entry.

In `let id = pdx(orbital_lab);`, `id` keeps type `token` regardless of later uses. Check each use independently. Both `$(id): technology` and `$(id): building` can define items with that spelling. Each reference must resolve in the registry its field requires.

In `let tech: id<technology> = pdx(orbital_lab);`, the annotation fixes the kind. Using `tech` as a building id is a type error even if a building has the same name.

### Constructing and checking a token

Bare names in build-time expressions must resolve to declarations. For an undeclared `tech_space_science_1` in `let base = tech_space_science_1;`, report “Unknown build-time name. For a script literal, write `pdx(tech_space_science_1)`.” Native script still accepts `has_technology = tech_space_science_1`.

Inside `pdx(...)`, interpolate strings, integers, tokens and typed ids. Check that the result is one unquoted token. For `let name = "two words";`, report “Expected one token, got two” at `pdx($(name))` and point to the string.

In [Eleven Seconds Early](echo.pdx), the first iteration joins `"tech_echo"`, `_` and `1`. The result is the token `tech_echo_1`. The key `$(id): technology` defines a technology with that name. The assignment `previous = id;` checks the token as an `id<technology>`. The next iteration uses it as a prerequisite. Collect the selected build's definitions before checking references.

Apply the same checked conversion from `token` to `id<T>` at initializers, assignments, arguments, record fields and returns. For a string from `let name = concat(prefix, "_", level);`, reject `previous = name;` at `name` with “Expected id<technology>, got string. Use pdx($(name)) to construct a token.” Accept `previous = pdx($(name));` when the token names a technology.

### Strings and localization

Build-time code uses `string` for both log messages and player-facing words. In a localization field, check the resulting string as inline text. In the ladder, `name = $(concat(title, " ", level))` supplies “Echo Cartography 1” for the first technology.

For an event option, `name = $("FASCINATING")` displays the literal word. `name = $(pdx(FASCINATING))` looks up the localization key. A `localization_key` value also selects a key. If the author writes `name = $(pdx(FASCINATNG))` and that key is absent, report “Unknown localization key FASCINATNG” at the misspelled token.

The `text` parameter kind in [Scripted trigger and effect declarations](https://linear.app/yeager-j/issue/PDX-24/scripted-trigger-and-effect-declarations) still describes localized script content.

### Numbers, records and lists

Integer literals have type `int`. Fractional literals have type `float`. Allow implicit conversion from `int` to `float`. The reverse conversion must be explicit. For example, `let total = 2000 * 1.5;` produces a `float`. In `let levels: int = 2.5;`, report “Expected int, got float” at `2.5`.

Each struct declaration defines a distinct type. Two structs with identical fields remain distinct. An alias for an imported struct names the same declaration. For a `Grant` value assigned to a `Study` variable, report “Expected Study, got Grant” at the value.

Each row must supply every field of its declared struct exactly once. The first release has no optional fields or field defaults. In [Eleven Seconds Early](echo.pdx), `Study { label: "Observe.", tech: pdx(tech_echo_1) }` supplies both fields. For `Study { label: "Observe." }`, report “Missing field tech” at that row even if the preceding row supplies it. Mark an unknown field at its name. Mark a duplicate at the second occurrence and link to the first. Check each value against the declared field type.

A list has one element type. Infer it from the elements or use the expected list type. In `[100, 200]` the elements are `int`. In `[100, "expensive"]`, report “Expected int, got string” at `"expensive"`. In a loop over `list<Study>`, the loop variable has type `Study`.

Both `let studies: list<Study> = [];` and `study_options!([]);` supply the element type, the latter through the [macro parameter](29-build-time-expression-grammar.md#declarations-and-names). For `let studies = [];`, report “Cannot infer the element type of this empty list. Add a list type annotation” at `[]`.
