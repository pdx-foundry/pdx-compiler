# Scripted trigger and effect declarations

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 08, 11
Map: [Augmented PDXScript](../map.md)

## Question

How does a modder write an optional scope declaration for a scripted trigger or scripted effect? Can the modder also declare its parameters? If so, how are those declarations checked against the body and calls? Show what each declaration emits as plain PDXScript.

Inputs: [How a feature looks in the augmented language](08-how-a-feature-looks-in-the-augmented-language.md) and [Scope checking model](11-scope-checking-model.md).

## Answer

Use either a native definition with an inferred signature or a function declaration. Both use ordinary PDXScript bodies and calls. The first release omits separate `scope` and `parameters` fields and function-style calls.

### Definitions and output

In a hand-written game file, the directory identifies a scripted trigger or effect. Check the file and preserve its bytes. In a mixed `.pdx` module, use the registry marker from [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).

```pdx
echo_can_listen: scripted_trigger = {
    has_technology = tech_space_science_1
    NOT = { has_country_flag = $FLAG$ }
}
```

An author can instead write the signature explicitly.

```pdx
scripted_trigger echo_can_listen<country>(FLAG: country_flag) {
    has_technology = tech_space_science_1
    NOT = { has_country_flag = $FLAG$ }
}
```

Either source emits this native definition in `common/scripted_triggers/`.

```pdx
echo_can_listen = {
    has_technology = tech_space_science_1
    NOT = { has_country_flag = $FLAG$ }
}
```

Call either form with `echo_can_listen = { FLAG = echo_heard }`. Keep native calls such as `is_regular_empire = yes` and `is_regular_empire = no` for triggers without parameters.

### Scopes

The first unnamed scope argument describes `THIS`. Name other slots, as in `<country, root: country, from: system, prev: planet>`. A union such as `<country | planet>` accepts either type at a call. Check the body for both. The same rules apply to triggers and effects.

Infer each omitted requirement from the body. For example, `<from: planet>` declares only `FROM`. Omitting the angle brackets leaves all slots to inference. A function with no parameters uses `()`.

Check each known call against the inferred and declared requirements. Point from an incompatible call to the declaration or body use. Keep checking known slots when another is uncertain. [Scope checking model](11-scope-checking-model.md)

### Parameters and calls

- A function lists every parameter, including names tested in conditional regions. An undeclared parameter is an error. Warn about an unused declaration. Each type can be omitted independently.
- Infer the most specific type consistent with the uses. For example, `has_technology = $TECH$` requires a `technology`. Using the same parameter inside `prefix_$TECH$` still permits a technology id. Report a proven conflict at the incompatible uses or at the declaration and use, even without a call.
- Use `number`, `bool`, a game id kind such as `technology` or `country_flag`, or a scope reference such as `scope<planet>`. Use `token` for one unquoted value or name fragment, `string` for ordinary character data such as a log message, `text` for localized display text and `localization_key` for a reference to existing text.
- Check calls for missing required arguments, unknown names, duplicate arguments and wrong types. Each is an error when proved. Apply the same checks to native definitions using the available signature. Follow forwarded parameters through nested calls and stop at cycles. Preserve any requirements already known.
- An unresolved type stays unknown. Continue independent checks and check the resulting script when concrete arguments become available. Apply [Strictness, escape hatches, and wrong rules](13-strictness-escape-hatches-and-wrong-rules.md). The first release has no strict mode.

### Defaults and optional arguments

```pdx
scripted_effect grant_resources<country>(ENERGY: number = 100, MINERALS?: number) {
    add_resource = { energy = $ENERGY$ }
    [[MINERALS] add_resource = { minerals = $MINERALS$ } ]
}
```

Emit the following in `common/scripted_effects/`.

```pdx
grant_resources = {
    add_resource = { energy = $ENERGY|100$ }
    [[MINERALS] add_resource = { minerals = $MINERALS$ } ]
}
```

- A signature default makes an argument optional and supplies the native default at each substitution. Preserve existing native defaults. Report conflicting signature and body defaults. Check defaults against the parameter type.
- A `?` permits omission without supplying a value. Check that every reachable use is safe when the argument is absent. A default does not make a conditional region run. Warn when a presence test on a defaulted parameter can hide its default.
- A function parameter with neither `?` nor a signature default is required even if a body use has a fallback. For native definitions, infer required arguments from reachable uses, defaults and conditional regions.

### Script supplied by the caller

```pdx
scripted_effect apply_to_planets<country>(CONDITION: trigger<planet>, ACTION: effect<planet>) {
    every_owned_planet = {
        limit = { $CONDITION$ }
        $ACTION$
    }
}

apply_to_planets = {
    CONDITION = { is_colony = yes }
    ACTION = { set_planet_flag = recently_surveyed }
}
```

The definition and the call emit the following script in their respective files. The call runs in a country effect block.

```pdx
apply_to_planets = {
    every_owned_planet = {
        limit = { $CONDITION$ }
        $ACTION$
    }
}

apply_to_planets = {
    CONDITION = "is_colony = yes"
    ACTION = "set_planet_flag = recently_surveyed"
}
```

Accept native quoted script too. In augmented source, convert a block argument to quoted script only when the parameter expects a trigger or effect. Preserve ordinary PDXScript block values. Vanilla uses quoted conditions and effects in `common/scripted_effects/psionic_auras_scripted_effects.txt` in the call to `setup_aura_clashing`.

Both parameter types accept the same scope arguments as declarations. Infer missing scope arguments from insertion sites. Check that each site matches the declared contract and that the supplied script works in every required context. An action inserted in country and planet scopes requires `effect<country | planet>`.

### Constructed names and dynamic flags

First substitute known arguments. In vanilla's `is_$ARG1$ = yes`, infer `token` for `ARG1`. With `ARG1 = pacifist`, check `is_pacifist = yes` in the execution scope. A fragment in `prefix_$NAME$` also requires a token. Check the complete name against the expected kind. [Reference checking and the set of known ids](12-reference-checking-and-the-set-of-known-ids.md)

For a dynamic flag, check the flag kind, the static part of the name and the scope expression separately. A setter for `rebel_empire_@root` can match a read of `rebel_empire_@prev` on a country. The game determines object identity at runtime. A valid dynamic flag alone causes no warning. Report a misspelled flag family or an invalid scope link when known.

Vanilla combines both forms in `common/scripted_effects/nomads_effects.txt` with `remove_carrier_flag = harvest_$RESOURCE$_target@root`. Given `RESOURCE = energy`, check the carrier flag family `harvest_energy_target` and the scope expression `root`. Preserve the original substitution and scope expression in the emitted definition.
