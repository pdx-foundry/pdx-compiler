# Research 02: copies of the cwtools Stellaris config

Ticket: [Which cwtools config to follow](https://linear.app/yeager-j/issue/PDX-3/which-cwtools-config-to-follow)

Date of research: 2026-12-03. All GitHub data came from read-only `gh` queries on public repositories. Local data came from read-only `git` and `diff` commands. Nothing was fetched, pulled, or changed.

## Short answer

- There are three public copies: upstream `cwtools/cwtools-stellaris-config`, the fork `DragonKnightOfBreeze/cwtools-stellaris-config` (copy B), and the owner's fork `yeager-j/cwtools-stellaris-config` (copy A).
- Upstream is almost stopped: last push 2026-06-11, last game version in its history is about 4.3.7 to 4.4. It is still the copy that the CWTools VS Code extension downloads.
- Copy B is the most current (Stellaris 4.6.0, last push 2026-11-28). Paradox Language Support (the JetBrains plugin) uses it as its "built-in" config.
- Copy A is behind B on game version (4.5.0) but has 20 owner-written rule fixes that B does not have.
- All three are MIT licensed.
- Copy A and copy B have diverged. Neither contains the other.

## Comparison table

| | Upstream (`cwtools/`) | Copy B (`DragonKnightOfBreeze/`) | Copy A (`yeager-j/`) |
|---|---|---|---|
| Maintainer | Account `17blue17` pushes nearly all recent commits | `DragonKnightOfBreeze` (author name in commits: `wuxuekun`) | `yeager-j` (the owner) |
| Last activity | Push 2026-06-11 | Push 2026-11-28 | Push 2026-09-22 |
| Game version covered | Rules about 4.3.7; a pull request titled "4.4" was closed, not merged | 4.6.0 (rules and `script-docs/v4.6.0`) | 4.5.0 (rules and `script-docs/v4.5.0`) |
| Used by | CWTools VS Code extension | Paradox Language Support (JetBrains); also the source of the pdx-ts SDK's fork | pdx-ts SDK (pinned submodule) |
| Pull request speed | 97 merged pull requests in the last 100: median 8 s, max about 51 days. Owner merges own pull requests at once. 2 outside pull requests in the sample, both closed unmerged | 12 merged, 0 open, 0 closed unmerged: median about 57 min, max about 38 days. Merged the owner's four pull requests (#17 to #20) in minutes to hours | Not applicable (personal fork). Pull requests #1 and #2 are inside the fork |
| License | MIT (copyright 2018 tboby) | MIT (same file) | MIT (same file) |
| Stars / forks | 33 / 35 | 4 / 6 | 0 / 0 |
| Open pull requests | 0 | 0 | 0 |
| Version marker | Tags `0.0.1` to `0.0.26` (last 2019-09-07); no recent tags | Same old tags. `script-docs/vX.Y.Z` folders hold game dumps | Same as B |
| Branches per game version | None for recent versions (only `master`) | Old branches only (`stellaris-dev-rules_2_9`, `_3_1`, `stellairs-dev-rules_4.5`). Work goes to `master` | Fork branches for fixes; `upstream/*` branches mirror B |

Sources:

- `gh repo view <repo> --json pushedAt,licenseInfo,stargazerCount,forkCount,parent`, run for all three repositories.
- `gh api repos/<repo>/pulls?state=all&per_page=100` with a jq filter for merge time. Upstream returned 97 merged pull requests, DragonKnightOfBreeze 12.
- `gh pr list --repo <repo> --state all` (upstream #520 by `F1r3Pr1nc3`, closed unmerged, and #523 "4.4", closed; DragonKnightOfBreeze #17 to #20 by `yeager-j`, merged).
- `gh api repos/<repo>/tags` and `gh api repos/<repo>/branches`.
- `git log`, `git branch -a`, `git tag` in both local copies.
- `LICENSE` files in both local copies (MIT, "Copyright (c) 2018 tboby").

The median for upstream is small because the maintainer opens and merges his own pull requests in the same moment (for example #522 created 09:54:00 and merged 09:54:11 on 2026-06-11). It does not show how fast the maintainer answers outside people. The two outside pull requests in the sample were closed without merge, and the maintainer made the same fix himself (#520 then #521).

## How each copy follows game versions

- **Upstream.** The README says tools use "the latest tag for `stable` and the latest commit for `latest`" (`README.md` in `cwtools/cwtools-stellaris-config`). The last tag is `0.0.26` from 2019. So "stable" is very old and "latest" is the head of `master`. Version data is only in commit and pull request titles (for example "4.3.7", "4.3.5"). Upstream has no `script-docs` folder (GitHub contents API returned 404 for `script-docs`).
- **Copy B.** One commit family per game version, named `Update cwt configs (Stellaris X.Y.Z)`. In the local clone: 1 commit for 4.5.0, 1 for 4.5.2, 12 for 4.6.0 after commit `cddc46b`. It also stores raw game documentation dumps in `script-docs/vX.Y.Z/` (24 version folders, from `v3.6.1` to `v4.6.0`). The `master` branch always targets the newest game version. There is no branch or tag for each game version.
- **Copy A.** Same layout as B, but the newest dump is `v4.5.0`. Its README states no version policy.

Source: `git log --format=... ` and `ls script-docs` in both local clones.

## Which tool uses which copy

- **CWTools VS Code extension.** `client/extension/extension.ts` sets `const stellarisRemote = "https://github.com/cwtools/cwtools-stellaris-config"` and picks it for the game `stellaris` (and as default). It passes a `rules_version` setting to the language server. Source: <https://github.com/cwtools/cwtools-vscode/blob/master/client/extension/extension.ts> (lines 19, 71, 117). The extension's last push was 2026-02-14 and its last release is `0.10.31` (2025-10-04). Source: `gh repo view cwtools/cwtools-vscode`. I did not read the server code that clones the repository, so the exact tag or branch rule (stable or latest) comes only from the config README above.
- **Paradox Language Support.** `cwt/README.md` lists, for each game, a "Built-in" repository (the DragonKnightOfBreeze fork) and a "Vanilla" repository (the `cwtools` one). For Stellaris: Built-in `DragonKnightOfBreeze/cwtools-stellaris-config`, Vanilla `cwtools/cwtools-stellaris-config`. `cwt/scripts/clone_all.sh` clones the fork and `pull_all.sh` runs `git pull origin master` on it. Source: <https://github.com/DragonKnightOfBreeze/Paradox-Language-Support/blob/master/cwt/README.md> and `cwt/scripts/`. The plugin's `NOTICE` also credits "cwtools-stellaris-config: Copyright (c) 2018 tboby". Plugin: latest release `v3.1.0` (2026-11-30), license GPL-3.0, last push 2026-12-03. Source: `gh repo view DragonKnightOfBreeze/Paradox-Language-Support`.
- **pdx-ts SDK.** See next section.

Note: Paradox Language Support has two roles for the vanilla repository. I only confirmed that it lists it; I did not confirm how or if the plugin reads it at run time.

## The pinned copy in the pdx-ts SDK

- `/Users/jackson/Developer/pdx-foundry/pdx-ts-sdk/.gitmodules` defines submodule `vendor/cwtools-stellaris-config` with URL `https://github.com/yeager-j/cwtools-stellaris-config.git`, branch `master`.
- The pinned commit (gitlink) is `76be5782683d09a9dbe304a512690eed6a2fa425` (`git ls-tree HEAD vendor/cwtools-stellaris-config`). This is the merge of owner pull request #2 ("document-specimen-contracts") in copy A. It is not copy A's head (`8574760`, a later merge of upstream B at 4.5.0).
- Why pinned: `packages/codegen-cwt/README.md` says the generator reads "a pinned cwtools config fork and version-matched Stellaris documentation dumps". The fork "is the source of truth for SDK rule fixes and retains versioned documentation dumps". "The superproject's gitlink is the version pin; do not copy files out of the fork or edit the detached submodule checkout." Update with `git submodule update --remote -- vendor/cwtools-stellaris-config`, then review the commit range and run all gates. `AGENTS.md` also calls it "a pinned submodule of our CWT config fork".
- The submodule folder in the SDK is empty on this machine (not checked out), so I could not read the pinned tree directly. I compared the pin against copy A's history instead: `git diff --stat 76be578 HEAD` in copy A shows 52 files changed (47 outside `script-docs`), which is the 4.5.0 import from copy B.

## What differs between copy A and copy B

Local state: A head `8574760` (2026-09-22, "Merge upstream master into fork"), B head `998b1ee` (2026-11-28), both equal to their `origin/master`.

History:

- Copy A's `upstream` remote is copy B. A's merge base with B is `cddc46b` ("Update cwt configs (Stellaris 4.5.0)", 2026-09-22).
- B has 33 commits after that point (4.5.2 on 2026-10-08, 12 commits for 4.6.0 in November, plus small fixes).
- A has 20 non-merge commits that B does not have (2026-08-12 to 2026-09-12, all by the owner). Examples: `mesage_variable_type` typo, `sceop[fleet]` typo, `fromform` typo, `value_int_field` typo, specimen scope fixes, particle and GFX path fixes, cardinality fixes, `any_*` iterator scope fixes.
- Check by search: the typos `mesage_variable_type`, `sceop[fleet]`, `fromform`, and `value_int_field` appear in B's `config/` (2, 1, 1, 1 hits) and in none of A's. So B has not taken these fixes. The owner's earlier pull requests #17 to #20 are in B (merged August).

Content of the differing paths (command: `git diff --no-index --stat A/config B/config`):

- `config/`: 72 files differ in the working trees: 69 modified, 2 added only in B (`common/ideologies.cwt`, `common/megastructure_modules.cwt`), 1 present only in A (`config/.DS_Store`, a macOS junk file). The line count of `config/` differences is 3213 added and 335 removed in B relative to A. This is rule content (triggers 625 lines, effects 754 lines, on_actions 200, game_rules 192, governments, megastructures, and others). The pattern is the 4.5.2 and 4.6.0 game update.
- `script-docs/`: 10 files only in B, in `v4.5.2/` and `v4.6.0/` (about 118 000 lines of game dump logs). This is version data only.
- Other differences: A has untracked `.DS_Store` files and local IDE files; B has none of the junk files. These are not rule data.
- Note: the ticket says "74 paths". My count with `--stat` is 72 under `config/` and 10 log files, which does not equal 74. The exact 74 probably depends on what was counted (for example, tracked files only, or with `.DS_Store`). I could not reproduce the number 74.
- Also in the other direction: the fix commits in A change rule content in files that B changed too, so a merge of B into A will likely give conflicts in the same files (not tested; I did not merge).

## Facts not found

- The exact rule by which the CWTools language server picks a tag or the `master` head for `rules_version` (the server code was not read).
- Whether Paradox Language Support reads the "Vanilla" `cwtools` repository at run time, or only lists it as a reference.
- Any written plan by the DragonKnightOfBreeze maintainer for how long the fork follows new game versions, or any promise on how fast he reviews outside pull requests (only the history is known: 12 merged, 0 rejected).
- Whether upstream `17blue17` plans to publish 4.4 and later versions. The "4.4" pull request was closed without merge; the reason is not stated in the data I read.
- Why the history of B and upstream shows `diverged` (B 760 commits ahead, 1509 behind, merge base from 2022-12-25) and which side has rules that the other does not. I did not compare rule content of B against upstream.
- The reason for the number 74 in the ticket (see above).
- Whether the owner intends to send copy A's 20 fixes to B as a pull request. No such pull request is open.
