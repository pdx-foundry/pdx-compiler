# Which cwtools config to follow

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

Which copies of the cwtools Stellaris config exist, who maintains each one, and how does each one follow game versions?

Two copies are on this machine and they differ in 74 paths: the owner's fork (`/Users/jackson/Developer/pdx-foundry/cwtools-stellaris-config`, remote `yeager-j`) and the DragonKnightOfBreeze fork (`/Users/jackson/Developer/cwtools-stellaris-config`, with changes for game version 4.6.0). There is also the upstream `cwtools/cwtools-stellaris-config`.

Report for each copy: the last activity, which tools use it (the CWTools extension, Paradox Language Support), how it marks or branches game versions, how fast it accepts pull requests, and what the 74 differing paths contain (rule content or only version data). State the license of each.

## Answer

Three public copies exist, all MIT licensed. Upstream `cwtools/cwtools-stellaris-config` is nearly stopped (last push 2026-06-11, rules about 4.3.7). The CWTools VS Code extension still downloads it. The `DragonKnightOfBreeze` fork is the most current (Stellaris 4.6.0, last push 2026-11-28). Paradox Language Support uses it as its built-in config. It merges outside pull requests fast (12 merged, 0 rejected, median under one hour), including four from the owner. None of the copies has a branch or tag per game version. The fork keeps one commit group per game version on `master`, plus game dumps in `script-docs/vX.Y.Z`. The owner's fork is at 4.5.0 and is the pdx-ts SDK pin. The two local copies have diverged. The DragonKnightOfBreeze copy has the 4.5.2 and 4.6.0 rule updates (72 differing `config/` files, plus `script-docs` dumps). The owner's fork has 20 fixes (typos, scopes, cardinality) that the DragonKnightOfBreeze copy lacks. Not found: the CWTools server's tag rule, and the source of the number 74.

Findings: [../research/02-cwtools-config-copies.md](../research/02-cwtools-config-copies.md)
