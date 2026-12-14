# Vanilla data supply

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 03, 07
Map: [Augmented PDXScript](../map.md)

## Question

Where does vanilla data come from when the compiler or the language server runs?

Decide:

- If a local Stellaris installation is required, or if the tool also works without one (for example in continuous integration) from a published set of ids and signatures.
- If the tool reads the installation each time or keeps a cache, and what makes the cache out of date.
- What occurs when the installed game version is different from the version the mod declares.
- If a published set of ids is made: what it can contain, given the redistribution facts.

Inputs: [How CWTools and Paradox Language Support work today](03-how-cwtools-and-paradox-language-support-work-today.md), and [What the compiler needs from a Stellaris installation](07-what-the-compiler-needs-from-a-stellaris-installation.md).

## Answer

### Checking and building without Stellaris

Every first-release mod can be checked and built without an installed game. The compiler and language server use the same standard library. The core library supplies built-in types and operations for the compiler version. The Stellaris library supplies vanilla definitions for a particular game version. The tool bundles a tested Stellaris library, so the default works offline.

```pdx
macro study(tech: technology) {
    trigger = { NOT = { has_technology = $tech$ } }
}

# Inside an event option
study! = tech_space_science_1
```

The core library defines how typed parameters are checked. The Stellaris library identifies `tech_space_science_1` as a technology. The checker also sees definitions from the mod and its named dependencies. [Reference checking and the set of known ids](12-reference-checking-and-the-set-of-known-ids.md)

### Selecting a library

Use the bundled library unless the project selects one of these alternatives in `pdx.toml`. Reject a configuration that sets both `version` and `path`.

Pin an exact published revision. For example, the second revision for Stellaris 4.6.1 is:

```toml
[stellaris]
version = "4.6.1-r.2"
```

Download a pin only on explicit request. Cache it locally by exact revision. A newer release leaves the cached revision valid. Changing the pin selects a different revision. If the requested revision is unavailable locally, stop the build, show the download command and offer the download as an editor quick fix. Never substitute another revision.

Alternatively, select a portable library by project-relative path. The author can commit it with the mod so another machine can build offline.

```toml
[stellaris]
path = "vendor/stellaris-4.8.0"
```

Compare the selected library’s game version with `supported_version` in `descriptor.mod`. Accept patch differences. Warn on a major or minor difference in either direction and continue with the selected library. Checking and building never consult the local installation. A game update cannot change the result or invalidate a cached revision.

### Generating definitions

An explicit generation command reads a local Stellaris installation. Authors can generate a library for a new game version before a published revision exists. Generation records the game version and the rule revision used to infer vanilla script signatures. The library keeps those inferred scopes until regeneration. Changing project rules affects checks on project source but does not recompute the stored signatures.

Apply the SDK’s content limits to both published and locally generated libraries. Include identifiers by kind, event ids and scopes, scripted trigger and effect signatures with parameter names and requirements, enum members, localization keys, sprite and sound names, and file paths. Exclude script bodies, parameter default values, localized text and asset contents. [What the compiler needs from a Stellaris installation](07-what-the-compiler-needs-from-a-stellaris-installation.md)

See [Stellaris library format and validation](32-stellaris-library-format-and-validation.md) for the remaining format and validation decisions.
