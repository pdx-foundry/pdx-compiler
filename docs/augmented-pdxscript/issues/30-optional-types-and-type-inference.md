# Optional types and type inference

Type: grilling
Status: claimed
Assignee: jackson
Blocked by: 19, 29
Map: [Augmented PDXScript](../map.md)

## Question

How does the checker infer omitted parameter types and validate explicit ones? Compare `macro study($tech)` with `macro study($tech: technology)` in [Eleven Seconds Early](../echo.pdx). Show how `has_technology = $tech` guides completion and a diagnostic at `study! = tech_ehco_1`. Cover conflicting uses, unconstrained parameters, recursive calls, defaults and TOML settings.

Trace `entries<token, RewardOption>` in [A Signal in the Dust](../mapped-event-options.pdx). Specify inference for empty and mixed blocks, loop bindings and the relation of `number` to `int` and `float`. Compare the vocabulary in [Scripted trigger and effect declarations](25-scripted-trigger-and-effect-declarations.md). Leave script placement to [Script blocks as macro arguments](40-script-blocks-as-template-arguments.md).

## Agreed so far

- A `token` is one unquoted value. Check an explicitly generic token independently at each use. A `technology` argument cannot serve as a building id even if both registries contain that name. Check a constructed token against its required kind. Collect selected definitions before checking references.
- A `string` supplies character data, including inline text in localization fields. Reject a string where a game id is required. In an option, `name = "FASCINATING"` supplies literal text. A token such as `FASCINATING` or a `localization_key` refers to a key. Mark a missing key at the misspelling. The scripted parameter kind `text` describes localized content.
- Integer literals have type `int` and fractional literals have type `float`. Widen integers implicitly. Reject implicit narrowing, for example `levels = 2.5`.
- Named record types remain distinct even with identical fields. Each row must supply each declared field exactly once, without field defaults. Mark missing fields at the row, unknown fields at the name and duplicates at the second occurrence with a link to the first. In contrast, an ordered entries block can repeat keys.
- Use an expected collection type when available. An empty collection needs a source for its element types. In [Research grants](../research-grants.pdx), `entries<technology, string>` supplies both loop binding types.
