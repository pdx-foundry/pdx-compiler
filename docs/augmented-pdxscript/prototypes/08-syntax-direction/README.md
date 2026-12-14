# Prototype: syntax direction

PROTOTYPE. Throwaway. No compiler reads these files.

Ticket: [How a feature looks in the augmented language](https://linear.app/yeager-j/issue/PDX-8/how-a-feature-looks-in-the-augmented-language)

## The feature

"Resonance", for a mod with the prefix `hello_galaxy`:

- A technology, "Crystal Resonance Theory". Its weight is 0 until the country has the flag `heard_the_hum`.
- A country event, "The Hum Returns". It sets the flag.
- An on-action hook. The event fires on `on_system_survey` (`THIS` is a country, `FROM` is a system).
- Five lines of English text.

## The files

| File | Content |
|---|---|
| [emitted/](emitted/) | The plain mod that all three candidates emit. Four files, 57 lines. |
| [candidate-a-annotations.txt](candidate-a-annotations.txt) | Added syntax is in `#:` comments. |
| [candidate-b-sigils.txt](candidate-b-sigils.txt) | Added syntax has a sigil: `%key` and `~name`. |
| [candidate-c-keywords.txt](candidate-c-keywords.txt) | Added syntax is a declaration with a keyword and no `=`. |
| [candidate-d-owner.txt](candidate-d-owner.txt) | **Chosen.** The owner's direction: keep `key = { }`, add a type after the key and added fields in the block. |

The candidates emit the same bytes. The script bodies (triggers, effects, fields) are plain PDXScript in all of them.

## Result

The owner rejected A, B, and C and gave candidate D. The reason: the language must only add to the syntax that modders know, and must not make them learn a different one.

Candidate D is 53 lines and 1134 bytes. After the first sketch, the owner added a flag declaration (`country_flag = <id>`) and whitespace lists, and moved the on-action wiring out of the event into a plain on-action block. Today's parser reads it with no diagnostic, but it reads `resonance_theory:` as a separate bare word, so the type after the key needs one new grammar rule. Vanilla has 0 lines of the shape `word: word =`.

## Comparison of A, B, and C

| Point | A: annotations | B: sigils | C: keywords |
|---|---|---|---|
| Source lines (emitted mod: 57) | 52 | 54 | 46 |
| Source bytes (emitted mod: 1377) | 1240 | 1108 | 988 |
| How added syntax is told apart | A comment that starts with `#:` | A token that starts with `%` or `~` | A line with a type word, a name, and no `=` |
| Id minting | None. The author writes the full id. The compiler can only check the prefix. | `~resonance_theory` at the definition and at each use | The declared name, with no marker, at the definition and at each use |
| Text | `#:` comment in the definition, or after a key line | `%name = "..."` | `name = "..."` inside a declaration |
| Registry of each item | `#: registry technology` before the items | Wrapper block `%technology = { }` | The type word of the declaration |
| Event scope contract | `#: from system` | `%from = system` | `from system` in the declaration head |
| On-action wiring | `#: on on_system_survey` | `%on = on_system_survey` | `on on_system_survey` in the declaration head |
| What today's parser does (tested) | Parses with no diagnostic, but drops the comments | Parses with no diagnostic. All tokens are kept. | Reads the head as bare words and repairs it (2 diagnostics) |
| Change to the parser | Keep `#:` comments | None for the syntax | New grammar rules for declarations |
| Collision with valid PDXScript | None. The file is valid PDXScript with the same meaning. | `%x` and `~x` are legal tokens, but vanilla has 0 tokens that start with `%` or `~` | A bare word before a key is legal, so the keywords must depend on context |
| What other tools see (CWTools, Paradox Language Support) | A normal script file | Unknown keys and unknown ids | Syntax that they cannot read |

## Known weak points

- **A.** The author types each full id and each localization key, so the source is almost as long as the emitted mod. A typing error inside a comment is easy to miss. Meaning in comments is fragile: a formatter or an editor command that changes comments can change the mod.
- **B.** Two sigils to learn. The file looks noisy. The wrapper blocks add one level of indentation.
- **C.** A name with a typing error is not an error by syntax: `heard_teh_hum` is a legal raw flag. The compiler can only tell by a declaration (`country_flag heard_the_hum`) and a check. Text depends on context: `name = "..."` is text inside a declaration and a key outside one.

## Variants that the candidates do not show

- A reserved word in place of the `%` sigil (for example `loc = { name = "..." }`). This is candidate B with a word as the marker. It has the collision risk of C.
- A mix: declaration heads from C with the `~` marker from B on each use of a minted id.
- A new expression syntax for script bodies (for example `!has_country_flag(x)`). Not shown, because the base checks work on plain PDXScript and the superset rule makes a second body syntax an addition, not a replacement.
