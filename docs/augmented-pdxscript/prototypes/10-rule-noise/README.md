# How noisy rule checks are on real script

[Compare the findings](review.html) or [read all 43 findings on vanilla](results/vanilla-all-keep.tsv). This is a throwaway checker for the [Augmented PDXScript map](https://linear.app/yeager-j/issue/PDX-1/map-augmented-pdxscript).

## Results

| Selected check | Vanilla Stellaris | Gigastructural Engineering |
| --- | ---: | ---: |
| Missing titles with first matching subtype only | 2,901 | 816 |
| Missing titles with all matching subtypes | 0 | 0 |
| Missing FROM with omitted slots cleared | 57 | 0 |
| Trigger type mismatch with the declared FROM kept | 38 | 0 |
| Trigger type mismatch with an explicit country FROM in army resources | 0 | 0 |
| Repeated technology fields under every interpretation | 5 | 0 |

**Apply all matching event subtypes.** Of 2,917 vanilla events that explicitly declare both triggered and hidden, 2,901 omit a title. The first-match interpretation stops at triggered and applies the visible-event title rule. Applying hidden as well makes the title optional. All 816 eligible mod events omit a title. The probe tests this pair and field only. Other subtype conflicts, including conflicting rules for the same field, need their own evidence.

**A nested omission cannot reliably type a slot.** Nineteen vanilla armies have 57 direct uses of FROM inside resource cost triggers. Clearing it reports all 57. Keeping the army's declared species FROM instead reports 38 uses of the country-only trigger `is_nomadic`. The other 19 blocks only call a scripted trigger, which the checker skips. A local experiment that supplies country in the nested rule removes all 38 reports. Vanilla supports the presence of FROM here. Neither reading of the unmodified rule correctly types it. The mod has no matching use. These results leave the general rule for omitted slots open.

**Field checks on 683 vanilla technologies found five repeated fields.** Three definitions repeat `start_tech = yes`, one repeats `is_dangerous = yes`, and one uses two different `prereqfor_desc` blocks. The first four are redundant declarations. The last describes two different unlocks and conflicts with the config's limit of one block. On 302 mod technologies the same checks found zero violations. An inline script can supply missing fields in 49 of those definitions, so the checker checks only explicit fields there.

## Approved messages

```text
common/technology/00_soc_tech.txt:3224: field `prereqfor_desc` specified more than once
  3217 | first specified here
  3224 | specified again here
```

```text
common/armies/01_assault_armies.txt:24: mismatched scope for `is_nomadic`
  22 | from = {
  24 | expected `country`, found `species`
note: the army rule declares `from` as `species` (armies.cwt:33)
```

## Cost on vanilla

Five consecutive single-process release runs on arm64 macOS with a warm filesystem cache. Each process builds a fresh index. Median times and process peak resident memory come from the [five run records](results/vanilla-benchmark.log).

| Stage | Median |
| --- | ---: |
| Read, parse, index and retain selected documents | 147.7 ms |
| Parsing within that stage | 81.5 ms |
| Inserting names and locations within that stage | 7.7 ms |
| Apply the selected checks and construct diagnostic messages | 1.2 ms |
| Process peak at the end of indexing / checking | 94.0 / 94.1 MiB |

All 2,351 loose `.txt` files under `common/` and `events/` were attempted (35.45 MB). One prose guide failed to parse. The parser made two repairs. The index stores 42,260 top-level block occurrences under 32,796 directory/name keys, with file and line locations. Events use their explicit id where available. Only the 211 documents from the three checked directories keep their full syntax tree. The total excludes loading the CWT rules and printing diagnostics. The peak includes rules, the index, retained trees, and parser allocations. The two memory readings are process high-water marks. This measures a name index and a small set of checks, with no project-wide reference resolution, editor edit, or localization and asset scan.

## Reproduce

From this directory run `sh run.sh`. It writes one TSV per combination (kind, file, line, definition, message), a run log, the repeated benchmark and the standalone review page. The local Rust dependency is the parser checkout named in the map. Override the game root, mod root, or config directory with `STELLARIS_PATH`, `MOD_PATH`, and `CONFIG_PATH`.

- Vanilla is Stellaris 4.6.1 (25d2). The earlier parser comparison used the 2,336 files both parsers accepted. This run attempts every text file in those two directories.
- The mod is Gigastructural Engineering & More 3.41.6, Workshop item 1121692237, targeting Stellaris 4.6. Its independent run attempted 1,345 files. One megastructure file failed to parse outside the checked directories. This run measures the mod's own files. It does not simulate a playset or check all game behavior.
- The DragonKnightOfBreeze config revision is `998b1ee43ad6e3601e5589b78045d7ef79e8f870`. Parser revision is `259170dd1e52a74bec2b955c67ced4ca8a751881`. The experiment does not change either checkout.
- The technology probe reads cardinality for eight named fields and checks explicit boolean and block shapes. Trigger scope checks cover declared technology and army clauses, boolean combinations, and direct FROM blocks in army resource triggers. They skip unrecognized triggers and scope changes. The event probe checks title presence only on explicitly triggered, hidden events without inheritance, a mean time to happen, or inline fields. The counts are diagnostics on this slice, not a false-positive rate for the entire config.
