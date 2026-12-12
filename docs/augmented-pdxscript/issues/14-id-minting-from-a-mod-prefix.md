# Id minting from a mod prefix

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 08
Map: [Augmented PDXScript](../map.md)

## Question

How does an author write a short logical name and get a prefixed, stable id in the emitted mod?

Decide:

- Where the mod prefix is declared.
- How a minted definition is written, and how it differs from a plain definition whose id is used as written (the superset rule requires that plain ids continue to work).
- How other places refer to a minted id: by the short name, with a marker, or by the full id.
- The form of the minted id for each registry (the SDK uses `<prefix>_<registry-segment>_<name>`, `GFX_<prefix>_<name>` for sprites, and `<namespace>.<number>` for events).
- What makes an id stable when a file is moved or renamed.

Inputs: [How a feature looks in the augmented language](08-how-a-feature-looks-in-the-augmented-language.md), and the SDK guide `guides/references-and-identity.mdx`.

## Answer

Authors write the exact game id at each definition and reference across all registries. A prefix is an ordinary part of the id that the author can choose. Moving or renaming the source file preserves the id.

For example, in a typed technology declaration the key is the game id. The type tells the compiler where to emit the definition. A prerequisite uses the same spelling, alongside any vanilla or dependency id:

```pdx
hello_galaxy_tech_resonance: technology = { ... }
hello_galaxy_tech_deep_resonance: technology = {
    prerequisites = { hello_galaxy_tech_resonance tech_space_science_1 }
}
```

The same rule covers event namespaces. With `namespace = resonance`, the event definition and its on-action both use `resonance.1`. The emitted id is `resonance.1`.

In the TypeScript SDK, a variable carries the minted id. PDXScript authors use the key directly. A second, shorter spelling would make lookup ambiguous. For example, giving exact ids priority would let a newly added dependency redirect an existing short reference.
