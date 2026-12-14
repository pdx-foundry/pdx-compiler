# What the cwtools rule language requires of a checker

Ticket: [What the cwtools rule language requires of a checker](https://linear.app/yeager-j/issue/PDX-2/what-the-cwtools-rule-language-requires-of-a-checker). Date of research: 2026-12-03.

## Short answer

- The `.cwt` format is small in syntax (it is PDXScript plus `## option` comments). It is large in meaning: about 40 constructs, and many of them need whole-project indexes (ids, value sets, complex enums, scope chains).
- **The two local config copies are not plain cwtools config.** They are the Paradox Language Support (PLS) dialect of the config. PLS is the JetBrains plugin by DragonKnightOfBreeze. The dialect adds options and value types that the cwtools source does not read. The most important one is `## scopes`, which carries the scope of 2,285 (owner fork) and 2,435 (DragonKnight fork) rules. The cwtools source ignores it. See "Dialect" below.
- A Rust checker must therefore decide which dialect it reads. The data it needs (trigger and effect scopes) is only in the PLS dialect.
- The pdx-ts generator is a *code generator*, not a *checker*. It reads the rules once, lowers them to TypeScript types, and does not check values. It reads most constructs. Its hand-written overlay has about 200 rows. About 30 of them state an error in the config (more if the 20 required-localisation rows count). These are candidate pull requests (see "Overlay entries").

## Sources and how they are cited

| Short name | Source | Version read |
|---|---|---|
| **Guidance** | cwtools config guidance, `https://github.com/tboby/cwtools/wiki/.cwt-config-file-guidance` (read from the wiki git repo `https://github.com/tboby/cwtools.wiki.git`, file `.cwt-config-file-guidance.md`) | wiki commit `f18f136` |
| **CWTools src** | `https://github.com/cwtools/cwtools` (F#), files under `CWTools/Rules/` and `CWTools/Process/Scopes/` | commit `b377453`, 2025-12-08 |
| **PLS ref** | `https://github.com/DragonKnightOfBreeze/Paradox-Language-Support`, `docs/en/ref-config-format.md` | commit `507f7bd` |
| **Config A** | `/Users/jackson/Developer/pdx-foundry/cwtools-stellaris-config/config` (owner's fork; upstream remote is the DragonKnight fork) | commit `8574760`, 2026-09-22, Stellaris 4.5.0 |
| **Config B** | `/Users/jackson/Developer/cwtools-stellaris-config/config` (DragonKnight fork) | commit `998b1ee`, 2026-11-28 |
| **Config U** | `https://github.com/cwtools/cwtools-stellaris-config` (the official cwtools config, for comparison only) | commit `99147ef`, 2026-06-11 |
| **codegen-cwt** | `/Users/jackson/Developer/pdx-foundry/pdx-ts-sdk/packages/codegen-cwt` | repo commit `cbbff42` |
| **pdxscript-rs cwt** | `/Users/jackson/Developer/pdx-foundry/pdxscript-rs/src/cwt.rs` | working tree |

The Guidance page is the only official format description. It is short (447 lines) and out of date in places. Where it is silent, this file cites the CWTools source. Web access worked. Nothing here comes from memory without a mark.

Frequencies are line counts over all `.cwt` files, shown as `A / B`. Grep patterns are in the appendix. Counts are approximate where a pattern can match a comment. "Difficulty" is my own assessment (not from a source): E = easy (local, one file), M = medium (needs a project-wide index or a small algorithm), H = hard (needs a model of game semantics).

## Dialect: the local configs are PLS-flavoured

Evidence:

- PLS ref says its format "is compatible with the CWTools config format in most cases, but differs in details and extension points" (`docs/en/ref-config-format.md` line 6). It marks about 40 of its sections "Not compatible" with CWTools.
- Config A and B use `## scopes = { ... }`. Config U uses it 0 times. CWTools src reads a rule's scope only from a comment that starts with `# scope =` (singular): `CWTools/Rules/RulesParser.fs:315`. A `## scopes` comment does not match. So cwtools ignores these annotations.
- In cwtools, trigger and effect scopes for Stellaris come from the game's own documentation dumps (Guidance line 406: "`triggers.log` is used to generate the scopes that triggers can be used in"). Config U ships these under `config/logs/`. The two local forks keep a `script-docs/` directory with dumps (A: `cwtools-stellaris-config/script-docs`, v3.6.1 to v3.99.1 beta) and also have the scopes inline.
- Other PLS-only forms present in A / B: `$any` (13 / 12), `$mesh_locator`, `$shader_effect`, `$parameter` and `$parameter_value` (3 / 3), `data_source = $script_value_reference` in `links.cwt`, `subtype[!a&!b]` expressions (8 / 8), `images = { ... }` blocks in types (82 / 87), `swap_type` (16 / 24), `union[...]` (0 / 6), and the options `## event_type` (390 / 416), `## group` (30 / 30), `## inject` (11 / 14), `## file_extensions` (61 / 61), `## modifier_categories` (19 / 19), `## color_type` (11 / 11), `## api_status` (8 / 13), `## per_definition` (5 / 5), `## cardinality_max_define` (7 / 7), `## tag` (2 / 2). Config U has 0 `$any`. CWTools src `RulesParser.fs` has no handling for `$` types.
- The `subtype[a&!b]` expression syntax is documented only in PLS ref (line 365). CWTools src takes everything after a leading `!` as one subtype name (`RulesParser.fs:593-596`), so `!a&!b` would be read as a subtype named `a&!b`. codegen-cwt does the same (`src/cwt/model.ts:364-367`). I did not test what either does with the 8 affected blocks.
- The owner's fork says its upstream is the DragonKnight fork (`git remote -v` in Config A). The pdx-ts SDK pins the owner's fork as a submodule (`packages/codegen-cwt/README.md`, "Inputs and outputs").

Consequence for the design: the compiler reads the PLS dialect (a superset in practice). cwtools-the-tool is not the reference implementation of that dialect. PLS is, and it is Kotlin code inside a JetBrains plugin.

## Table of constructs

Columns: meaning, frequency in the Stellaris config (A / B), difficulty for a Rust checker, handled by codegen-cwt (yes / no / part).

### Top-level structure

| Construct | Meaning | A / B | Difficulty | codegen-cwt |
|---|---|---|---|---|
| `type[x] = { path = ... }` | Binds a folder to a definition type. The rule named `x` at top level checks each definition. Guidance lines 146-172. | 257 / 265 | M. Needs a file-to-type matcher and an id index. | yes. Content manifest is an allowlist (`src/policy/manifest.ts`). |
| `path`, `path_strict`, `path_file`, `path_extension` | Which files belong to the type. Guidance 164-166. | 268 / 273 | E | yes (`src/cwt/rules.ts:454`, `:770-785`) |
| `name_field` | The id comes from a field, not the top-level key. Guidance 160. | 56 / 60 | E | yes (`rules.ts:615`) |
| `skip_root_key` | Skip one or more wrapper keys. Forms: `any`, a name, `{ a b }`, `!=`. Guidance 161-163. | 19 / 22 | M | yes (`rules.ts:121`, `:774`) |
| `## type_key_filter` | Type or subtype applies only if the top-level key equals (or, with `<>`, differs from) a value or list. Guidance 167, 233. | 98 / 101 (8 use `<>`) | E | yes (`rules.ts:733`) |
| `type_per_file`, `unique`, `starts_with`, `## graph_related_types` | Type starts at file root; duplicate-id error; key prefix filter; graph view. Guidance 168-172. | 3 / 3, 2 / 2, 0 / 0, 5 / 5 | E. The graph option is tool-only. | no for these four. Not needed for generation. |
| `subtype[x] = { rules }` in a type | A named variant, chosen by matching rules. Guidance 175-237. | 343 / 345 uses | M. See note 1. | part. All arms are read. `&` is not. |
| `subtype[x] = {..}` inside a body rule | Rules that apply only when the definition has that subtype. `subtype[!x]` negates. | included above; `subtype[!` 44 / 44 | M | yes (`model.ts:364`) |
| `## group` on a subtype | Subtypes in one group exclude each other (PLS). | 30 / 30 | E | yes (`rules.ts:755`) |
| `localisation = { name = "$_x" }` in a type | Keys that must exist in localisation for each id. `## required`, `## primary`. Guidance 241-276. | 146 / 152 blocks; `## required` 8 / 8; `## primary` 24 / 24 | M. Needs the localisation index and the "only when referenced" rule. | part. Read in `rules.ts:130`, `:641`. `## required` is mostly not used by the rules, so the overlay adds 20 required slots. |
| `modifiers = { "$_x" = category }` in a type | Modifier names generated from each id. Guidance 279-311. | 3 / 3 | M | no. Handled by hand policy (`src/policy/modifiers.ts`). |
| `images`, `swap_type`, `row[...]`, `location` | PLS type extensions. | 82 / 87, 16 / 24, 1 / 1, about 78 | M | no (only `swap_type` through hand policy, `src/policy/content-swaps.ts`) |

Note 1. Guidance says subtypes "are tested in order, and if none match then there is no subtype" (line 176). CWTools src does not do this. It tests every subtype, keeps each one whose rules pass (run without cardinality enforcement), then drops those named in `onlyIfNot` (`RuleValidationService.fs:846-889`). More than one subtype can match. PLS ref line 353 says subtypes in one `## group` are mutually exclusive. A Rust checker needs a stated rule. Event scope depends on this: event subtypes `country`, `planet`, etc. are chosen by `type_key_filter` and give `## push_scope` (`config/events/events.cwt` lines 29-75 in A).

### Reusable rule parts

| Construct | Meaning | A / B | Difficulty | codegen-cwt |
|---|---|---|---|---|
| `alias[cat:name] = rule` | One rule in a named group. Used for every trigger, effect, modifier. Guidance 316-350. | 2,484 / 2,633 (trigger 1,151 / 1,225; effect 1,153 / 1,228) | M. Index by category; match a key to one alias. | yes |
| `alias_name[cat] = alias_match_left[cat]` | "Any alias of this category may appear here." Splice. | 1,163 / 1,257 | M. Key lookup, with fall-through to `<scripted_trigger>`-style templated aliases and scope-link chains. Recursive. | yes (kinds `aliasName`, `aliasMatchLeft`) |
| `single_alias[x] = {..}` and `single_alias_right[x]` | A named block reused on the value side. Guidance 354-379. | 24 / 27 definitions; 1,561 / 1,649 uses | E. Expand lazily (recursion exists). | yes (`model.ts` `via`) |
| `enum[x] = { v v }` | Closed set of values. Guidance 97-112. | 215 / 221 definitions; 295 / 303 uses as value | E | yes |
| `complex_enum[x] = { path name }` | Set built from the shape of other files: walk files under `path`, follow `name`, take the key at `enum_name`. `start_from_root`. Guidance 114-133. | 28 / 28 | H. Needs a pattern matcher over mod and vanilla files. Its result feeds checks in other files. | part. Treated as a plain enum (`model.ts:188`); contents come from game files elsewhere. |
| `value_set[x]` / `value[x]` | Open set of names the script invents (flags, event targets). `value[x]` accepts any name used by some `value_set[x]`. Guidance 136-142. | 101 / 105 and 175 / 178 | M. Needs a whole-project pass, then a second pass. Order-independent. | yes (kind `valueSet`) |
| `<type>` and `<type.subtype>` | Value is an id of that type (and subtype). Guidance 84. | 1,811 / 1,872 total; `<x.y>` 195 / 198 | M. Needs mod ids plus vanilla ids, and subtype resolution for each definition. | yes for `<x>`; `<x.y>` goes through subtype refs (`src/lower/content-reference.ts`) |
| `pre_<type>_suf`, `a_enum[x]_b` templates | Value with a fixed prefix and suffix around a reference. Guidance 85. | about 172 / 175 | M. A small matcher. | no. A word that is not exactly `<..>` becomes a literal (`model.ts:314-325`). |
| `int = {..}`, `<type> = {..}`, `enum[x] = {..}`, `scalar = {..}` as keys | Key filters: any key of that kind. | enum 215 / 221; `<type>` 232 / 245; scalar, int, float, bool 31 / 31 | M. Key matching has to try these after exact keys. | yes (`model.ts:355-359`, kind `computed`) |

### Value types on the right-hand side

| Construct | Meaning | A / B | Difficulty | codegen-cwt |
|---|---|---|---|---|
| `bool` | `yes` or `no` | 1,327 / 1,413 | E | yes |
| `int`, `int[a..b]` | Integer, optional range, `inf` allowed. Guidance 72. | 1,537 / 1,560; ranges 51 / 51 | E | yes |
| `float`, `float[a..b]` | Number. Guidance 73. | 1,290 / 1,288; ranges 21 / 21 | E | yes |
| `scalar` | Any string. | 383 / 380 | E | yes |
| `percentage_field` | Value ends in `%`. | 10 / 10 | E | part. Lowered to float (`model.ts:238`). |
| `localisation`, `_synced`, `_inline` | A localisation key or a quoted text. The inline form rejects quoted keys. | 400 / 444; inline 4 / 4; synced 0 / 0 | M. Needs the localisation index. | part. All three become one `localisation` kind. |
| `filepath`, `filepath[dir,ext]`, `filename[dir]` | File must exist in mod or game. | 123 / 123 | M. Needs a file index of vanilla and mod. | part. Both become `string` (`model.ts:178-182`). |
| `icon[dir]` | `dir/x.dds` exists for value `x`. | 32 / 32 | M. Same index. | yes |
| `date_field`, `variable_field`, `int_variable_field` | Date; number or variable. | 0 / 0 in Stellaris | E | part (variable fields map to `valueField`) |
| `value_field`, `int_value_field` | A number, a variable, a script value, or a scope chain that ends in a value. Written with `==` in some places. Guidance 91-92. | 349 / 399; 537 / 588 | H. Needs script values, variables (`var:`, `@name`), and value links. | part. Lowered to `valueField` and not checked. |
| `scope[x]`, `scope_field` | Value is a scope chain such as `root.owner` that ends in scope `x`. Guidance 87-88. | 282 / 318; `scope_field` 13 / 13 | H. See "Scope annotations". | part. Lowered to a scope type; chain not parsed at check time. |
| `scope_group[x]` | A scope chain that ends in any scope of a named group (PLS and upstream `scopes.cwt` both have groups). | 328 / 329 (`target_country` 229) | H | yes (`model.ts:195`) |
| `alias_keys_field[cat]` | Value is a key of an alias category (used by `switch`, `trigger:`). Guidance 93. | 11 / 11 | M | part (becomes `scalar`) |
| `colour_field` | A color block. | 4 / 4 | E | part (kind `colour`) |
| `$any`, `$parameter`, `$parameter_value`, `$mesh_locator`, `$shader_effect` | PLS "open type" and scripted-argument markers. | 13 + 3 + about 22 | M | no. Skipped as `parameterised-placeholder` (`src/lower/script-shape.ts:45`), or handled by an overlay (`pdxmesh.meshsettings.shader`). |
| Literal word (`yes`, `country`) | The value must equal this word. | very many | E | yes |

### Operators and quoting

| Construct | Meaning | A / B | Difficulty | codegen-cwt |
|---|---|---|---|---|
| `==` in a rule | The trigger is a "comparable": script may write `count > 4`. Guidance 391. | 445 / 487 | M. The checker must accept `<`, `>`, `<=`, `>=`, `!=` where the rule says `==`. | yes (`comparison` field) |
| `!=` and `<>` in rules | Negative options (`type_key_filter <> x`). | `<>` 8 / 8; `!=` 0 | E | yes (`negated`) |
| Quoted keys `"bow" = {..}` | Key must be quoted exactly or not; options `key_required_quotes`. | 64 / 60 | E | yes |

### Options (`##` comments)

| Option | Meaning | A / B (lines) | Difficulty | codegen-cwt |
|---|---|---|---|---|
| `## cardinality = min..max` | Count of the rule in its parent. `~min` is a soft minimum (warning). `inf` is no limit. **Default when absent is 1..1.** Guidance 385-386; default in CWTools src `RulesParser.fs:285` (`None -> 1, 1, true`). | 6,710 / 7,205; `~` 18 / 17; `inf` 910 / 982 | M. Count per parent, per rule. | yes |
| `## scopes = x` / `{ x y }` | The rule may be used only when THIS is one of these scopes (PLS). | 2,285 / 2,435 | M. See below. | yes (`model.ts:544`) |
| `## scope = x` | Same, singular (cwtools form). | 1 / 1 | M | yes |
| `## push_scope = x` | The block below runs with THIS = x. | 642 / 685 | M | yes |
| `## replace_scopes = { this = a root = b from = c .. }` | The block below runs with these slots replaced. | 1,332 / 1,438; singular form 6 / 6 | M | yes |
| `## severity = x` | Change the error level. Also a type option for warning-only types. | 84 / 84 | E | no. Not used in generation. |
| `## event_type = x` | On an on-action: which event kind it fires (PLS). | 390 / 416 | E | yes (`rules.ts:846`) |
| `## api_status = removed` | The rule is gone from the game. | 8 / 13 | E | yes (`rules.ts:34`, `:570`) |
| `## inject`, `## file_extensions`, `## modifier_categories`, `## color_type`, `## per_definition`, `## cardinality_max_define`, `## tag`, `## optional`, `## display_name` | PLS and tool options. `optional` and `required` are localisation markers. | 11 / 14; 61; 19; 11; 5; 7; 2; 113 / 120; 20 | E to M | no, except `file_extensions` partly |
| `###` doc comments | Documentation text for completion. | 7,388 / 7,840 | E | yes (docs are copied into the generated API) |

### Special files

| File | Meaning | Size (A) | Difficulty | codegen-cwt |
|---|---|---|---|---|
| `scopes.cwt` | Scope names, aliases, `is_subscope_of`; `scope_groups`. | 37 scopes; 8 groups | E | yes |
| `links.cwt` | One-step scope links (`owner`, `capital_scope`) with input and output scopes; some from data (`from_data`, `prefix`, `data_source`). Guidance 416-436. | 95 entries; 5 from data | H. Chain resolution (see below). | yes (`lower/links.ts`); `value-link` and `data-link` entries are skipped (`script-shape.ts:79-80`) |
| `scope_links.cwt`, `localisation_links.cwt`, `localisation.cwt` | Scope links for localisation `[Root.GetName]` chains, promotions, commands. | 24 lines; 183 lines; 195 lines | M | no |
| `modifiers.cwt`, `modifier_categories.cwt` | Modifier names with a category, and category to scopes. Guidance 441-442. | 568 entries; 30 categories | E to M | yes |
| `modifier_rule.cwt` | Weight and modifier-block grammar. | 114 lines | M | yes |
| `on_actions.cwt`, `game_rules.cwt` | Declared on-actions with scope and event type; game rule bodies. | 2,510 / 1,542 lines | E | part. `on_actions` yes. `game_rules` through type rules. |
| `overrides.cwt` | Per-folder duplicate-id load rule: `fios`, `lios`, `dupl`, `ordered` (PLS). | 37 lines | E to read; M to apply | no |
| `enums.cwt`, `dlc_list.cwt`, `database_object_types.cwt`, `pre_triggers.cwt`, `aliases.cwt`, `mod_descriptors.cwt` | Plain enums and aliases. | small | E | yes (some) |
| `folders.cwt`, `values.cwt` | Named in Guidance (lines 438-445). Not present in Config A or B. Config U has `folders.cwt`. | not found in A / B | n/a | no |

## Scope annotations

**What the config states**

- `## scopes` on an alias (PLS dialect): the scopes where the trigger or effect may be written. Present on 1,140 of 1,151 triggers and 1,143 of 1,153 effects in Config A. Value `any` appears 312 times (A).
- `## push_scope = x` on a rule: inside the rule's block THIS is x. On a trigger or effect this is the "iterator" or "scope changer" (for example `every_owned_planet` pushes `planet`). Present on 310 effects and 108 triggers (A). It is also on type subtypes (the event kinds).
- `## replace_scopes = { this = a root = b from = c ... }` on a rule: sets named slots (`this`, `root`, `from` to `fromfromfromfrom`, and `prev` to `prevprevprevprev`) for the block. Used for definition bodies whose THIS and ROOT are fixed by the game (all `common/*` triggers, `on_actions`, game rules).
- `scopes.cwt`: the scope names, their aliases (`system`, `galacticobject`, `galactic_object`), and `is_subscope_of` (planet is a subscope of carrier). Lines 1-30 of A. Then `scope_groups` such as `target_country` (the scopes that coerce to a country).
- `links.cwt`: each link has `input_scopes` and `output_scope`. A scope chain `root.owner.capital_scope` is checked by following links from the current scope.

**What a checker must do (from CWTools src)**

- Hold a scope context: `Root`, `From` (list), and a stack `Scopes` whose head is the current scope. `CWTools/Process/Scopes/Scopes.fs:61-80`.
- At a type's root, the context starts from the subtype's `push_scope`, else the rule's `push_scope`, else `replace_scopes` (Root = root, else this), else "any" (`RuleValidationService.fs:893-917`). A `push_scope` here sets Root, From = empty, Scopes = [x].
- Inside a block, `push_scope` pushes onto the stack (`:638-643`). `replace_scopes` replaces only the slots it names. A slot it omits is kept (`:645-678`).
- A rule with required scopes passes if the current scope is "any" or is a subscope of one of them (`:680-700`, `IsOfScope`).
- A scope-valued field (`scope[x]`, `scope_group[x]`) is checked by walking the chain in `FieldValidators.fs` (`checkScopeField`, line 550) with `ChangeScope` (`Scopes.fs:82-136`).

**Differences between sources that the design must settle**

1. *Omitted slots in `replace_scopes`.* CWTools src keeps an omitted slot. codegen-cwt states the opposite: "a scope it leaves out is cleared, not inherited" (`src/cwt/model.ts:104-111`, `:475-485`). The PLS ref says `prev` slots are not supported (line 167) but Config A and B use `prev` in 17 lines, and CWTools src reads them. Which reading is correct for the game is not stated in any source I read.
2. *`## scopes` is not read by cwtools* (see Dialect). A checker that wants trigger scopes must read `## scopes`, or read the documentation dumps. The pdx-ts generator reads both and records the differences in `src/drift-baseline.json`: for triggers 3 rules only in the config and 6 only in the dump; for effects 3 and 1; links 1 and 0; modifiers 5 and 0. Eight named scope disagreements are recorded with a chosen authority: five pick the config, one is mixed, one picks the dump ("documentation-scope-fallback": concrete rules with no `## scopes` annotation), and one has no authority (an abstract placeholder).
3. *Rules with no scope annotation.* In A, 11 triggers and 10 effects have no `## scopes` (the templated `<scripted_trigger>` and `<scripted_effect>` rules and a few others). The ledger of generator gaps in codegen-cwt is empty (`src/policy/script-gaps.ts:92`, `SCRIPT_GENERATION_GAPS = []`).
4. *Scope of fields inside definitions with no annotation.* The overlay adds scopes by hand for several (see below). The rules leave them as "any".
5. *Authoring-time scope information.* Scripted triggers and effects have no declared scope in the rules (Config A line `alias[trigger:<scripted_trigger>]` is `## scope = any`). The map's "Author-declared signatures" item depends on this.

## Overlay entries in codegen-cwt

Location: `/Users/jackson/Developer/pdx-foundry/pdx-ts-sdk/packages/codegen-cwt/src/overlay/` (files `fields.ts`, `localisation.ts`, `patches.ts`, `identity.ts`, `grafts.ts`, `mints.ts`, `script.ts`, index in `index.ts`). The index says: "every place the generated API deliberately departs from a mechanical reading of the rules, each row carrying its reason" (`overlay/index.ts:2-3`). `overlay/audit.ts` fails the build if a row names something that no longer exists. There are about 200 rows. Many are about API shape and are not config errors.

Counts come from a small script over the files (rows found by a regex, so +/- a few). Rows that state a config error are marked **ERR**. Each row gives the reason as stated in the file, shortened.

### ERR: the rules are wrong, incomplete, or stale (candidate pull requests)

Cardinality and requiredness that the game data contradicts (`overlay/fields.ts`, `CONTENT_FIELD_OVERRIDES`):

- `ship_size.ship_category`, `ship_size.mutation_components_size`, `ship_size.space_fauna_values`: `subtype[space_fauna]` marks them required. 11, 46, and 25 of 63 shipped ship sizes omit them (fields.ts:840-866).
- `decision.custom_tooltip`: no cardinality, so required; written in 4 of 111 decisions (:902).
- `mission.sound`: the config comment says optional with default `yes`; no cardinality (:948).
- `technology.mod_weight_if_group_picked`: declared `0..inf`, but exactly one block in each of 34 definitions (:993).
- `technology.prereqfor_desc` and `technology.technology_swap.prereqfor_desc`: declared `0..1` (technologies_consolidated.cwt:241 and :164-172); the game writes two blocks in some (:1007, :1053).
- `megastructure.triggered_country_modifier`: declared `0..1`; `22_shroud_seal.txt` writes two (:1252).
- `ship_size.graphical_culture`: both arms `0..2`, but no ship size writes it twice in 263 (:1093).
- `building.ai_resource_production`: 12 definitions repeat a block declared once (:1063).
- `EFFECT_FIELD_CARDINALITY_OVERRIDES` (`script.ts:376`): `declare_war` (war name is optional per game docs), `copy_ascension_perks_from` and `copy_traditions_from` (several exceptions allowed), `create_balanced_fleet` (design list optional), `storm_apply_aftermath_modifier` (up to ten severities), `create_country` (a field with no cardinality, default `no`).

Scope omissions or errors:

- `mission.potential_operator` and `mission.possible_operator`: the config documents FROMFROM as the issuer country but omits it from `replace_scopes` (fields.ts:957, :966).
- `relic.ai_weight`: no scope; all 56 shipped weights use country triggers (:975).
- `country_ship_of_size_limit.show`: no scope; all 7 shipped entries write a country condition (:1179).
- `decision`: body annotated with the common `carrier` parent only; all 111 shipped decisions are planet-valid (`CONTENT_SCOPE_PARAMETERS`, :413). This one is a judgement more than an error.

Missing fields and wrong values:

- `create_ambient_object`: game documentation accepts `target = <target>`; rule omits it. `create_ship`: `create_colony = yes/no` omitted (`script.ts:343-375`).
- `trait_has_any_tag`: the config summary was copied from an unrelated trigger (`TRIGGER_DOC_SUMMARY_OVERRIDES`, `script.ts:241`).
- `hidden_progress`, `simple_progress`: the rule body is an inline trigger list, but the game documentation says these are display wrappers that evaluate on the same scope (`ENCLOSING_SCOPE_TRIGGER_WRAPPERS`, `script.ts:270-296`).
- `pdxmesh.meshsettings.shader`: `shader = $shader_effect` reads as a one-member literal that nothing satisfies; vanilla writes 47 shader names (fields.ts:222).
- `pdxparticle.type` and `pdxmesh.animation.type`: reference types (`<particle_type>`, `<model_animation>`) whose definitions live in `.asset` files the SDK does not model (:1266, :1280). This is a limit of the SDK, not an error in the rules.
- `ASSET_PATH_FIELDS` (9 rows): `filepath` with no directory where the game writes a mod-root path, versus `filename[dir]` where the value is a bare name (fields.ts:34-95). The rules do declare the two forms differently. The overlay audits which are which.
- `FLAT_SUBTYPE_ARMS`: `ship_size.bio_ship` and `opinion_modifier.triggered_opinion_modifier`: 2 of 286 and 3 of 114 shipped definitions carry fields that the subtype declares as exclusive (`identity.ts:212`).
- `REQUIRED_LOCALISATION` (20 rows): each row is a `name` slot that every shipped definition resolves, but the rules do not mark `## required`. Examples: `technology.name` 692 of 692, `static_modifier.name` 3,081 of 3,081, `tradition_category.name` 32 of 33 (`localisation.ts:29-72`). `SYNTHETIC_LOCALISATION`: `archaeological_site_type.desc` has no pattern in the rules.
- `EFFECT_VALUE_TYPE_OVERRIDES`: `set_situation_approach` takes a typed reference (`script.ts:470`). SDK choice.

Scope drift (in `src/drift-baseline.json`, `scopeResolutions`): carrier missing from the dump and the retired `pop` scope still named; ship predicates on the `design` scope; system-megastructure iterators listed as universal; global trait iterators listed as `no_scope`; tradition removal effects listed as universal. In each the config is chosen as correct. These are errors in the dump, not in the config.

### Not config errors (API or product choices; no pull request needed)

- `FIELD_WIDENINGS` (3 rows): `technology.category` and `technology.tier` accept a bare value; `shader` accepts a string (`fields.ts:203`).
- `CONTENT_DECLINED_FIELDS` (3 rows): `change_orbit` in three initializers. It is positional syntax that one array field cannot keep (`fields.ts:255-292`).
- `CONTENT_FIELD_DOCS` (about 30 rows): extra documentation text.
- `CONTENT_FIELD_OVERRIDES` shape rows (about 20 more): map shapes for keyed blocks, `GovernmentTriggerBlock` for `civic_or_origin.potential` and `.possible` and `species_class.possible*`, swap identity, repeated structs (`REPEATED_STRUCT_DEFINITIONS`, 4 rows), `identityName`, `localizationFamily`.
- `CONTENT_SCOPE_PARAMETERS` for `static_modifier`, `special_project`, `mission`: the scope is the author's choice, which the rules cannot state (`fields.ts:437-560`).
- `EFFECT_EXTENSION_SEAMS` (9 rows), `HAND_WRITTEN_CONTENT_DEFINERS` (2), `CONTENT_WITNESSES` (2), `CONTENT_CONTRIBUTION_SINKS` (1), `MINT_SHAPE_OVERLAYS` (3), `EXACT_NAME_MINTS` (2), `FILE_STEM_OVERLAYS` (3), `CONTENT_PATCH_REGISTRIES` (4), `PATCH_WIDENINGS` (1): SDK machinery for checked references and patching.
- `EXTRA_ALIAS_CATEGORIES` (7 rows): `name`, `pop_pre_trigger`, `colony_pre_trigger`, `government_trigger`, `fleet_action`, `planet_initializer`, `moon_initializer`. The rules define these categories in files that no content type pulls in, so the generator loads them by hand.
- `MODIFIER_FAMILY_OVERLAYS`, `COMPLEX_ENUM_REFERENCE_OVERLAYS`, `SCRIPTED_MODIFIER_CATEGORY_MAP`: modifier and tag references. The map note says the rule set "does not parse enums.cwt metadata" (`script.ts:57-60`).
- `UNIVERSAL_SCOPES = {all, any}` (`script.ts:14`): both words mean "every scope".

A compiler that checks (instead of generating types) does not need most of the second list. It does need every ERR row, because each one is a place where a faithful checker would give a false error on valid vanilla-style code.

## What codegen-cwt already handles

Pipeline: parse, reconcile with the documentation dumps, lower, apply policy and overlay, emit TypeScript (`packages/codegen-cwt/README.md`, "Pipeline"). Files: `src/cwt/` (lexer, parser, model, rules loader), `src/lower/`, `src/policy/`, `src/overlay/`, `src/reconcile/`.

- Parsing and classification: `src/cwt/model.ts` classifies values into 19 kinds (bool, int, float, scalar, localisation, valueField, enum, typeRef, valueSet, scope, scopeGroup, filepath, icon, colour, aliasMatchLeft, singleAliasRight, block, unknownKeyword, literal). Unknown bracketed words are reported (`unknown-keyword`). Option values that cannot be read are reported (`malformed-option-value`).
- Rules loader: reads 17 fixed base files plus each file a content type names (`src/cwt/load.ts:20-52`).
- Scope work: reads `## scopes`, `## scope`, `## push_scope`, `## replace_scope(s)` and builds a scope context per block (`model.ts:425-560`). Reconciles scope claims with the documentation dumps (`src/reconcile/`).
- Not done because it is a generator: value checks, id indexes, scope chain parsing, complex enum collection, localisation key existence, file existence, comparison operators beyond a flag, `overrides.cwt`, `images`, templates like `pre_<x>_suf`.
- Skip categories (rules it cannot emit) are listed in `src/lower/script-shape.ts:39-84`. The reviewed gap ledger is empty, so every rule is emitted or excluded by policy.

The Rust CWT reader `pdxscript-rs/src/cwt.rs` (380 lines) is a syntax layer only. It keeps raw scalar text, the operators `=` and `==`, the block structure, and `##` and `###` annotations attached to the next node with spans. It reports orphan annotations and parse errors as diagnostics. It does not classify values, read options, or resolve aliases. So the semantic layer (what `model.ts` does, about 565 lines of TypeScript, plus `rules.ts` at 1,252) does not exist in Rust yet. The reader does not parse `!=` or `<>` as operators; it keeps option text raw, so `<>` inside a `##` option is left for the option reader. (Whether a bare `!=` rule key parses was not tested; the config has 0 uses.)

## Facts not found

- No official statement of how cwtools orders or resolves several matching subtypes. The Guidance says "in order"; the source tests all (see note 1).
- No source states the intended meaning of an omitted slot in nested `replace_scopes`. CWTools src and codegen-cwt differ.
- No published grammar of the PLS dialect beyond the PLS reference. PLS is Kotlin code; its resolver rules are the real definition. I read only the reference, not the Kotlin source.
- Frequency of each construct in the game's *own* files (how often a rule is exercised) was not measured. Frequencies here are counts in the config only.
- No measure of how many vanilla files each rule family covers or how many diagnostics a checker would give today. Whether the config gives zero false errors on vanilla Stellaris 4.x was not tested.
- `folders.cwt` and `values.cwt`, which the Guidance names, are not in Config A or B. Config U has `folders.cwt`. I did not find what replaces `values.cwt` in the PLS dialect.
- `localisation_synced`, `date_field`, `variable_field`, `starts_with`, `modifier[...]`, `define[...]`, `tags`, `database_object[...]`: 0 uses in Stellaris config A and B. They exist in PLS or cwtools but are unused here.
- Overlay row counts are from a regex script; a few multi-line rows may be miscounted.
- Whether any of the ERR rows is already fixed in the DragonKnight fork (Config B is newer than A) was not checked row by row. The overlay was written against the pinned submodule commit `76be578`, which is neither A nor B.
- The effect of `subtype[!a&!b]` on the cwtools and codegen-cwt readers was not run.

## Appendix: grep patterns

Counts use `grep -E -c` over the concatenation of all `.cwt` files under each `config` directory. Main patterns: `type[` definitions `^\s*type\[[^]]+\]\s*=`; subtype `subtype\[[^]]+\]`; enum definition `^\s*enum\[[^]]+\]\s*=`; complex enum `complex_enum\[`; value sets `value_set\[` and `(=|\s)value\[[^]]+\]`; `<type>` `<[a-z_A-Z.0-9]+>`; alias definitions `^\s*alias\[[^]]+\]\s*=`; `alias_name\[`; `single_alias_right\[`; options by name: `^\s*##\s*NAME` with the option name read as the first word after `##` (census in the first block of the table above). Per-category alias scope coverage used a small Python script that reads the comment block above each `alias[cat:` line.
