# How noisy rule checks are on real script

Type: prototype
Status: resolved
Assignee: jackson
Blocked by: 01
Map: [Augmented PDXScript](../map.md)

## Question

When the cwtools rules are applied to script that is known to work, how many false errors come out, and of which kinds?

The cwtools config contains inaccuracies. A compiler that stops on each rule violation is only usable if false errors are rare. Build a throwaway checker: parse files with `pdxscript-rs`, apply a small part of the rules (field validation and scope checks for one or two registries, for example technologies and events), and run it on the vanilla files and on one published mod. Vanilla script works in the game, so each error on vanilla is an error in the rules or in the checker.

Use the run on vanilla to settle two points that no source answers: how more than one matching subtype resolves (first match, or all matches), and what an omitted slot in a nested `replace_scopes` means (kept, or cleared). The reading that gives no errors on vanilla is the correct one.

Also record the time and the memory that the throwaway checker uses to index all vanilla files and to run its checks. Parsing is known to be fast (2,336 files in less than 100 ms). The cost of the index and the checks is not known, and [Engine architecture shared by the compiler and the language server](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md) needs it.

The owner reacts to the list of findings and to how the errors read. The result feeds [Strictness, escape hatches, and wrong rules](13-strictness-escape-hatches-and-wrong-rules.md).

Input: [What the cwtools rule language requires of a checker](01-what-the-cwtools-rule-language-requires-of-a-checker.md).

## Answer

Apply all matching event subtypes. This removed 2,901 false title reports in vanilla and 816 in Gigastructural Engineering. Five vanilla technologies repeat a field. Four repeat a flag, and one uses two different unlock descriptions.

The army sample establishes that `from` exists in resource cost triggers. Clearing it produced 57 reports. Keeping its declared species type produced 38 mismatches. Declaring country in the nested rule removed all 38. [Scope checking model](11-scope-checking-model.md) carries the open question about the general treatment of an omitted slot.

The owner approved “field specified more than once” with both occurrences marked, and “mismatched scope” with the trigger name, expected and found scopes, and a note identifying the rule that supplied the scope.

The five-run medians were 147.7 ms to read, parse and index vanilla, and 1.2 ms for the selected checks. Peak resident memory reached 94.1 MiB. [Measurements and approved messages](../prototypes/10-rule-noise/README.md) · [Compare the rule interpretations](../prototypes/10-rule-noise/review.html)
