# Feature-oriented source files and project layout

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 03, 08
Map: [Augmented PDXScript](../map.md)

## Question

How is a project laid out, and how does the compiler map source files to the directories that Stellaris requires?

Decide:

- The file extension of a source file. Use the facts on conflicts with other tools.
- How one source file holds content of more than one registry (a technology, its events, its on-action hooks), and how each item is marked with its registry.
- How the compiler names the emitted files, and what an author controls.
- How plain `.txt` files in the game's own directory layout live together with feature-oriented files in one project. This is the path for step-by-step adoption of an existing mod.
- If files must be listed in a project file (the SDK requires an explicit list of Features) or if the compiler finds them.
- What the project file holds (mod name, game version, source roots).
- If source files need imports, or if all names are global as in PDXScript.

Inputs: [How CWTools and Paradox Language Support work today](03-how-cwtools-and-paradox-language-support-work-today.md), [How a feature looks in the augmented language](08-how-a-feature-looks-in-the-augmented-language.md), and the SDK guide `guides/features.mdx`.

## Answer

A **module** groups related mod content. Authors write augmented source in `.pdx` files under `src/`. The default entry point is `src/mod.pdx`. The optional project file `pdx.toml` can select another entry, for example `entry = "src/galaxy.pdx"`. Any entry can contain game content and declare modules. The mod name and supported game version come from `descriptor.mod`. Project-local rule overrides and pass-through exclusions belong in `pdx.toml`.

### Module tree

```pdx
# src/galaxy.pdx
module = resonance
```

```pdx
# src/resonance.pdx
module = events
module = technologies
```

The entry resolves top-level modules relative to its directory. Here the compiler finds `src/resonance.pdx`, then `src/resonance/events.pdx` and `src/resonance/technologies.pdx`. Moving the entry from `src/mod.pdx` to `src/galaxy.pdx` keeps those paths valid. The build follows declarations. The editor can flag an undeclared file such as `src/resonance/draft.pdx` as outside the build.

Game ids are visible across the mod, including its hand-written files. Only `module = ...` adds a module to the build. A macro call leaves module selection and order unchanged. Generated items belong to the calling module. See [Macro declarations and invocation](41-inline-script-declarations-and-invocation.md).

### Emitted files

The registry determines the output directory. An author-chosen id needs a registry marker, as in `tech_resonance: technology = { … }`. Report a missing marker at the definition. A native key such as `country_event` already identifies its registry. Technologies, events, and on-action hooks can share a module. [On-action wiring](18-on-action-wiring.md) decides how hook contributions merge.

The entry's own content uses its filename stem. Each top-level module has its own output name, which defaults to its stem and applies throughout its subtree. Thus an event in `src/galaxy.pdx` goes to `events/galaxy.txt`. Events declared anywhere in the `resonance` subtree go to `events/resonance.txt`, and its technologies go to `common/technology/resonance.txt`.

Set `output_name = zz_resonance` in `src/resonance.pdx` to preserve an existing filename during migration. It changes the names of the module's per-module outputs, including `events/zz_resonance.txt` and `localisation/english/zz_resonance_l_english.yml`. Game ids and localization keys stay stable. The entry can also set its own output name.

### Incremental adoption

Copy existing mod files outside `src/` at their original relative paths, including custom files such as `thumbnail.png` and `credits.txt`. Check hand-written game script as plain PDXScript and preserve its bytes. A quoted event title in a hand-written event therefore retains its native meaning. Exclude compiler inputs, version-control metadata, the build output directory, and author-configured exclusions. If generated and hand-written files claim the same output path, stop the build and identify both sources.
