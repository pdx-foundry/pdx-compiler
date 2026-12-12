# Rule data supply

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 01, 02
Map: [Augmented PDXScript](../map.md)

## Question

Which copy of the cwtools config does the tool follow, and how does that rule data get to a user's machine?

Decide:

- Which copy to follow (upstream, the owner's fork, or a different fork), and where pull requests go.
- Which dialect of the rule language the tool reads. The current copies use the Paradox Language Support dialect, which has options that the CWTools source ignores (for example `## scopes`). Only the Paradox Language Support reference describes that dialect.
- How the rule data is delivered: built into the program, downloaded, or read from a path that the user sets.
- How rule data is matched to the game version of the user, and what occurs when the two do not match.
- If the tool reads `.cwt` files directly each time, or changes them to a faster form first.
- How a user gets a rule correction before a new release of the tool.

Inputs: [What the cwtools rule language requires of a checker](01-what-the-cwtools-rule-language-requires-of-a-checker.md), and [Which cwtools config to follow](02-which-cwtools-config-to-follow.md).

## Answer

### Source and loading

Follow [DragonKnightOfBreeze’s Stellaris config](https://github.com/DragonKnightOfBreeze/cwtools-stellaris-config) directly. Read the Paradox Language Support dialect, including `## scopes`. Send corrections there as pull requests, including the outstanding fixes from the owner’s fork.

Ship the same tested revision of the original `.cwt` files with the compiler and language server. The default rules work offline from the first run. Each process parses the selected revision once at startup and keeps the rules in memory. The language server reuses them across edits. Defer ahead-of-time compilation until measurements justify it.

### Pins and corrections

Without a pin, use the bundled revision. To choose any commit from the selected repository, set its full hash in `pdx.toml`. For example, this pin selects a revision for Stellaris 4.6.

```toml
[rules]
revision = "998b1ee43ad6e3601e5589b78045d7ef79e8f870"
```

Download a revision only on explicit request and store it locally. If the pinned revision is missing, stop the build, identify the revision and show the download command. Offer the same download as an editor quick fix. Never substitute the bundled rules or change the pin automatically.

While a correction is pending, the author can use a project rule override as described in [Strictness, escape hatches, and wrong rules](13-strictness-escape-hatches-and-wrong-rules.md). After the correction merges, the author can pin and download the corrected commit before the next compiler release.

### Compatibility

Record the verified Stellaris version with bundled rules. For a downloaded revision, estimate its game version from the highest stable version in that commit’s `script-docs/` directories. Warn if the version is unknown.

Compare the rule version with `supported_version` in `descriptor.mod`. Accept patch differences. For example, 4.6.0 rules match both `4.6.*` and `4.6.1`. Warn if the major or minor version differs in either direction. A version warning alone allows checking and building to continue. [Vanilla data supply](21-vanilla-data-supply.md) covers differences between the installed game and the mod’s target.

If the tool cannot interpret a construct that affects validation, reject the revision and stop the build. Identify the construct and its location in the rule file. Suggest updating the compiler or selecting an earlier revision.
