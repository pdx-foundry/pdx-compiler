# Reference checking and the set of known ids

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 01, 07
Map: [Augmented PDXScript](../map.md)

## Question

Which references does the compiler check, and against which set of known ids?

Decide:

- Which kinds of reference are checked: registry ids (a technology named in `prerequisites`), event ids, scripted triggers and effects, flags, variables, saved event targets, localization keys, sprite names.
- Where the known ids come from: the mod's own source files, vanilla data, and possibly other mods.
- How an author refers to an id that the compiler cannot know (content of a different mod, or content of a newer game version) without an error.
- If a reference to an id of the wrong registry is an error (a building where a technology is expected).
- If flags and variables must be declared, or if their uses are collected and compared.

Inputs: [What the cwtools rule language requires of a checker](01-what-the-cwtools-rule-language-requires-of-a-checker.md), [What the compiler needs from a Stellaris installation](07-what-the-compiler-needs-from-a-stellaris-installation.md), and the SDK guide `guides/references-and-identity.mdx`.

## Answer

- Check registry ids, event ids, scripted trigger and effect names, localization keys, and sprite names by the kind the field expects. Collect definitions from the whole mod, vanilla data, and mods the author names as dependencies. File order does not affect lookup. A building used in technology `prerequisites` is an error at the reference.
- An author can declare the exact name and kind of an external id when its definition is unavailable. References still receive spelling and kind checks. The declaration emits no game content. [Other mods and external id declarations](26-other-mods-and-external-id-declarations.md) covers the authoring syntax and dependency lookup.
- In plain PDXScript, a setter makes a flag or variable name known. A read or clear alone does not establish the name. Report an unresolved name at that use unless a matching declaration or setter makes it known. This checks the name independently of whether the setter runs during play.
- Track flag names by kind. A country and a planet can each have a flag named `surveyed`. A setter for one kind cannot satisfy a read of the other. Authors can declare both kinds explicitly in the same source:

  ```pdx
  country_flag = surveyed
  planet_flag = surveyed
  ```

  Each declaration covers uses of its own kind. If an author declares only the country flag and uses the name as a planet flag, report the kind mismatch. The declarations emit no game content.
- For a scripted parameter, take the expected kind from its use in the body and the name from the call. For `has_country_flag = prefix_$NAME$` called with `NAME = contact`, check the country flag `prefix_contact`. Point from an invalid argument to the body use that supplies the requirement. If either the kind or the resulting name is unknown, skip that reference check and continue the others.
- For an undeclared local event target, look for a save that can reach the read. A save in an independent event chain cannot establish the name. Report an unresolved name when no save can reach the read. If the checker cannot establish whether the chains connect, leave the read uncertain. [Scope checking model](11-scope-checking-model.md) covers the scope types of reachable saves and declared targets.
