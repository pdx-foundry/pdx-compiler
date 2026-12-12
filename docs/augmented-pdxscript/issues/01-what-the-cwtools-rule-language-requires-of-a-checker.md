# What the cwtools rule language requires of a checker

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

Which constructs does the cwtools rule language (`.cwt`) have, and what must a Rust checker implement to apply them to a PDXScript file?

Give a list of constructs (types, subtypes, aliases, enums, complex enums, value sets, cardinality, scope annotations such as `## scope`, `## push_scope`, `## replace_scope`, links, modifiers, localisation rules, and any others). For each one, state what it means, how frequently the Stellaris config uses it, and how hard it is to implement.

Then state what the pdx-ts generator already handles: read `packages/codegen-cwt` in the pdx-ts SDK (its parse and lower steps, and its hand-written overlay of departures from the rules). List the overlay entries, because each one is a known error in the config and a possible pull request.

Sources: the cwtools config guidance in the cwtools project, the CWTools source code where the guidance is silent, the two local copies of the config, and `packages/codegen-cwt`.

## Answer

The rule language has about 40 constructs. Its syntax is PDXScript plus `## option` comments, but many constructs need project-wide indexes: ids, value sets, complex enums, scope chains. The hardest are scope fields (`scope[x]`, `scope_group[x]`), `value_field`, and complex enums.

Both local config copies use the Paradox Language Support dialect, not plain cwtools. The key difference: trigger and effect scopes are in `## scopes` (about 2,300 rules). The cwtools source ignores this annotation. So the compiler must pick a dialect. The Paradox Language Support reference is the only description of it.

Sources disagree on two points: how many subtypes can match (the guidance says first match; the source keeps all matches), and what an omitted slot in `replace_scopes` means.

The pdx-ts generator already reads `## scopes`, `push_scope`, `replace_scopes`, cardinality, aliases, enums, and value sets. It does not check values. Its overlay has about 200 rows. About 30 state real config errors (wrong cardinality, missing scope, missing field): each is a pull request candidate. The Rust reader in pdxscript-rs is syntax only.

Details: [findings](../research/01-cwtools-rule-language.md)
