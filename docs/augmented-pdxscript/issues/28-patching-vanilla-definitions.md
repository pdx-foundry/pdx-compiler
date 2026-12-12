# Patching vanilla definitions

Type: grilling
Status: resolved
Blocked by: 12, 16
Map: [Augmented PDXScript](../map.md)

## Question

How does an author change a vanilla definition, and how does the compiler establish that Stellaris will load the intended change?

Use a change to one vanilla technology as the example. Decide how the author identifies the target and writes the change, what file the compiler emits, and what it reports when the load order is uncertain. Account for hand-written files that already ship in the same mod.

Inputs include [Reference checking and the set of known ids](12-reference-checking-and-the-set-of-known-ids.md) and [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).

## Out of scope

Defer compiler-assisted patching beyond the first release. Preserving untouched fields requires the full vanilla definition, which the Stellaris library omits under [Vanilla data supply](21-vanilla-data-supply.md). Authors can still supply complete replacements as ordinary PDXScript under [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md). The compiler does not guarantee that a replacement wins load order.
