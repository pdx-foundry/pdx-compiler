# Strictness, escape hatches, and wrong rules

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 10
Map: [Augmented PDXScript](../map.md)

## Question

When does a finding stop the build, and what can an author do when the finding is wrong?

Decide:

- Which findings are errors that stop output and which are warnings. The pdx-ts SDK stops on each error ("if the compiler rejects the mod, it does not ship the broken folder").
- If an existing plain mod gets a softer mode when it first adopts the tool.
- The escape hatches: a suppression for one line or one block, an "unchecked" form for one value, a setting for a full file.
- What an author does when a cwtools rule is wrong. The fixed decision is that the correction goes to the config as a pull request. Decide what the author does until that pull request is merged and released (a local rule override, a suppression, or nothing).

Input: [How noisy rule checks are on real script](10-how-noisy-rule-checks-are-on-real-script.md), and the SDK guide `guides/warnings-and-diagnostics.mdx`.

## Answer

**Build policy.** A definite violation of an active rule is an error and stops output. A possible problem, such as an event target that might be overwritten with an incompatible scope, is a warning and allows output. Existing plain mods use the same policy from day one. An author can check the whole mod before the first build.

**Scope cast.** An author can assert the type of a scope at one use. In an army cost trigger, the checker accepts the asserted country scope and checks the contents of the block against it.

```pdx
from as country = {
    is_nomadic = no
}
```

This emits `from = { is_nomadic = no }`. For a reference to an unavailable definition, use an [external id declaration](12-reference-checking-and-the-set-of-known-ids.md). The first version omits a general `unchecked` value.

**Rule override.** Send a correction to the upstream cwtools config as a pull request. While waiting for the release, an author can correct the affected rule in the project file.

```pdx
rule_override = {
    path = "army.resources"
    from = country
}
```

This sets the type of `FROM` wherever the project uses the army resource rule. Other slots keep their types. Warn if updated rule data already supplies the correction. Report an error at the override if its rule path no longer exists.

**Suppression.** A comment can suppress one diagnostic code on the next physical line. The code is required. A reason after `--` is optional.

```pdx
# pdx-ignore-next-line duplicate-field -- This block describes the vocational genes unlock.
prereqfor_desc = {
    custom = {
        title = "TECH_UNLOCK_VOCATIONAL_GENES_TITLE"
        desc = "TECH_UNLOCK_VOCATIONAL_GENES_DESC"
    }
}
```

Placed above the second field, the comment suppresses the duplicate-field finding there. Checks inside the block still run. Warn if the next line produces no finding with that code. The first version omits whole-block and whole-file suppression.
