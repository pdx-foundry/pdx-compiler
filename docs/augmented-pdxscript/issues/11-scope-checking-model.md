# Scope checking model

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 01, 07
Map: [Augmented PDXScript](../map.md)

## Question

How does the compiler know the scope at each point of a plain PDXScript file, and what does it do when it cannot know?

Decide:

- Where the first scope of a block comes from (the registry field, the event kind, the on-action).
- How scope changes are followed (scope links, `PREV`, `FROM`, `ROOT`, saved event targets, variables that hold a scope).
- How to type an omitted slot in nested `replace_scopes` when vanilla uses the slot and the outer rule supplies a conflicting type. See [How noisy rule checks are on real script](10-how-noisy-rule-checks-are-on-real-script.md).
- How the scope of a scripted trigger or scripted effect is found: inferred from its body, taken from its call sites, or declared.
- What occurs at a transition the rules do not describe: an error, a warning, or a switch to "unknown scope" that turns off checks below it.
- Which pdx-ts behaviors carry over (refusal of an uncertain `PREV` path) and which do not apply, because the author now writes `prev` directly.

Inputs: [What the cwtools rule language requires of a checker](01-what-the-cwtools-rule-language-requires-of-a-checker.md), [What the compiler needs from a Stellaris installation](07-what-the-compiler-needs-from-a-stellaris-installation.md), and the SDK guide `guides/scope-and-context.mdx`.

## Answer

- Start with the scopes supplied by the registry field, event kind, or on-action. Track `THIS`, `ROOT`, and `FROM` separately.
- Nested blocks inherit their parent's scope unless a rule specifies a change. Conditionals and `hidden_effect` preserve the scope context. A nested `replace_scopes` changes only the slots it names. The army-cost conflict calls for a rule correction that sets the nested `FROM` to country.
- When a transition cannot be determined, mark only the affected scope unknown. Accept an explicit `prev` whose type is unknown. Continue independent checks, including checks under a known `root`. Report a scope mismatch when it can be proved.
- Modders can declare a scope for a scripted trigger or scripted effect. When the declaration is absent, infer the scope requirement from the definition's contents.
- Check the body in its declared scope. Mark a command that requires an incompatible scope. At each known call, check the caller against the declared or inferred requirement. Point from an incompatible call to the declaration when one exists.
- Follow scope links using their input and output types. A scope push advances `PREV`. A scope-preserving wrapper leaves it in place. Inside `planet → owner → hidden_effect`, `THIS` is the owner country and `PREV` is the planet.
- Allow a top-level declaration that gives a saved event target one scope type. Check every known save against it, including the first. Saving a different object of the same type is valid. Saving an incompatible type is an error. Use the declared type when checking reads. [Event scope contracts](17-event-scope-contracts.md) owns the declaration syntax.
- For an undeclared saved event target, warn at a save that can overwrite an earlier save with an incompatible scope type. Mark both saves. Independent event chains can reuse a local target name. At a read, keep the types from the saves that can reach it and report a use that is invalid for a possible type.
- Ordinary Stellaris variables hold values. Using one where a scope is required is a type error. Use a saved event target to refer to a game object.
