# Other mods and external id declarations

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 12
Map: [Augmented PDXScript](../map.md)

## Question

How does an author name a mod dependency so its definitions are available to the checker? How does the checker locate that mod and report a missing dependency?

When the definition is unavailable, how does the author declare an external id and its kind? Show a technology supplied by another mod and an id from a newer game version. Both declarations must support reference checks and emit no game content.

Input: [Reference checking and the set of known ids](12-reference-checking-and-the-set-of-known-ids.md).

## Answer

### Compiler dependencies

Name each compiler dependency in `pdx.toml`. Choose one source per name.

```toml
[dependencies]
gigastructures = { workshop = "1121692237" }
partner = { path = "../PartnerMod" }
survey = { library = "vendor/survey" }
```

- `workshop` selects an installed Steam Workshop item by id. Search the local Steam libraries for `steamapps/workshop/content/281990/<id>`. Never download an item implicitly.
- `path` selects a playable mod directory. Read its ordinary game files.
- `library` selects a portable snapshot of a mod's ids and signatures. Authors can generate it explicitly and commit it with the project. A Workshop update then leaves the selected definitions unchanged. See [Stellaris library format and validation](32-stellaris-library-format-and-validation.md).

Resolve relative paths from the directory containing `pdx.toml`. Accept absolute paths and warn that they are machine-specific. Dependency names identify inputs in configuration and diagnostics. Script uses the exact game ids. The emitted mod excludes compiler dependencies and their libraries.

Read only the dependencies listed here. Leave `descriptor.mod` under author control. Its dependencies can affect runtime precedence without supplying definitions to the compiler. For example, in Stellaris 4.6.1, A and B supplied the same file path with A first in the playset. B's file won until A named B in its outer `.mod` file. Editing only the inner `descriptor.mod` without refreshing the outer file had no effect in that test.

### Checks and diagnostics

Extract definitions and infer script signatures. Check the author's uses of them. Omit diagnostics about unrelated errors inside dependencies. If a dependency is missing, stop the build with one error at its entry in `pdx.toml`. Identify the dependency and the location searched. Continue independent checks and suppress errors that follow only from the missing input.

Dependency order does not affect lookup. If two dependencies supply the technology `tech_quasi_neural_net`, a technology reference to that id resolves. If two signatures disagree, warn at affected calls and check the requirements they share. The checker does not predict which definition wins at runtime.

### External id declarations

When a definition is unavailable, declare its kind and exact id in a top-level `external` block in any included module. No supplier is required. For example, a project without the Gigastructures dependency can declare its technology alongside a hypothetical technology from a newer game version.

```pdx
external = {
    technology = tech_quasi_neural_net
    technology = tech_quantum_navigation
}

# Inside a technology definition
prerequisites = { tech_quasi_neural_net tech_quantum_navigation }
```

Declarations apply throughout the mod and emit nothing. The prerequisite list keeps both ids. A misspelling or a use in a field that requires a building is an error under [Reference checking and the set of known ids](12-reference-checking-and-the-set-of-known-ids.md). Declaring an id does not satisfy a missing dependency listed in `pdx.toml`.

```pdx
external = {
    scripted_trigger = has_detected_echo
    scripted_trigger has_charted_rift<country>()
    scripted_effect chart_rift<country>(TARGET: scope<system>)
    country_event = partner.42
    country_event = { id = partner.43 from = system }
}
```

An id alone establishes the name and kind. Omitted script requirements remain unknown. An explicit `()` declares zero parameters. Apply [Scripted trigger and effect declarations](25-scripted-trigger-and-effect-declarations.md) to supplied signatures and [Event scope contracts](17-event-scope-contracts.md) to declared event slots. Both events above require a country recipient. Only `partner.43` requires a system in `FROM`.

Prefer a real definition of the same kind and id when it becomes available. Warn that the external declaration is redundant. Warn on identical external declarations. Conflicting external declarations for the same kind and id are an error at both locations.
