# How a feature looks in the augmented language

Type: prototype
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

What is the syntax direction for the added features?

Take one real feature (the "resonance" example of the pdx-ts README: a technology, an event, an on-action hook, and their text). Write it as rough source in two or three different candidate styles, each with the PDXScript and localization it emits. The owner reacts, and the reaction fixes the direction.

The candidates must differ on the points that matter:

- How added syntax is told apart from PDXScript keys, so that the superset rule holds (new keywords, a sigil, annotations in comments, or blocks with a marker).
- How much the author writes in comparison with plain PDXScript. The source must not be longer than the PDXScript it replaces.
- How the five authoring features show up together in one file: id minting, localization next to the definition, a feature-oriented file, an event scope contract, and on-action wiring.

The result is a direction and a list of rejected styles, not a final grammar. The tickets for each feature settle the details.

## Prototype

[prototypes/08-syntax-direction/](../prototypes/08-syntax-direction/README.md): four candidates (annotations in comments, sigils, keywords, and the owner's direction) and the mod that they emit.

## Answer

**Direction: augment in place.** The owner gave this direction after the three candidates. It is [candidate D](../prototypes/08-syntax-direction/candidate-d-owner.txt).

The principle: the language only adds to the syntax that modders know. It does not make them learn a different syntax.

- Each item keeps the PDXScript shape `key = { }`.
- An item whose key is its id gets a type after the key: `resonance_theory: technology = { }`.
- Added features are plain fields inside the block, with no marker:
  - text: `name = "..."`, `desc = "..."`, `title = "..."`
  - event scope contract: `from = system`
- On-action wiring is not a field of the event. The owner's first sketch had `on_action = { }` in the event, and the owner withdrew it: an on-action has weights (`random_events = { 150 = 0 50 = situation.2000 }`), and authors want to see the weights of one on-action in one place. Candidate D has a plain on-action block (`on_system_survey = { events = { resonance.1 } }`) in the same source file as the event. This adds no syntax.
- Lists use whitespace, as in PDXScript. There are no commas.
- A flag is declared at the top level with its type: `country_flag = hello_galaxy_heard_the_hum`. The line is not emitted. A use with a different type (`set_planet_flag = hello_galaxy_heard_the_hum`) is an error.
- The prototype used short ids (`resonance_theory`, `resonance.1`). The later decision on exact game ids supersedes this part of the prototype. [Id minting from a mod prefix](14-id-minting-from-a-mod-prefix.md)
- Script bodies stay plain PDXScript.

For the example feature, the source is 53 lines and the emitted mod is 57 lines.

**Rejected styles.** Each makes modders learn a notation that PDXScript does not have.

- A, annotations in `#:` comments.
- B, sigils (`%key` for compiler keys, `~name` for ids of the mod).
- C, declarations with a keyword and no `=` (`technology resonance_theory { }`, `country_event resonance.1 from system on on_system_survey { }`).

**Open points for the feature tickets.** The direction does not settle these.

- [Id minting from a mod prefix](14-id-minting-from-a-mod-prefix.md): with no marker, how the compiler tells a short id from an id that is used as written. The type after the key marks the technology. Nothing marks `id = resonance.1`. The superset rule needs a rule here. The owner's flag example has the full id; the ticket decides if a declared flag can be short.
- [Localization next to the definition](15-localization-next-to-the-definition.md): in plain PDXScript, `title = "..."` holds a localization key. The ticket must give the rule that tells text from a key.
- [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md): `name: type` is the registry marker. Today's parser reads `resonance_theory:` as a separate bare word with no diagnostic, so the form needs one new grammar rule. Vanilla has 0 lines of the shape `word: word =`.
- [Event scope contracts](17-event-scope-contracts.md): `from = system` is a field at the top level of the event. Inside a trigger or an effect, `from = { }` stays a scope link.
- [On-action wiring](18-on-action-wiring.md): the final form. The owner's condition is that the weights of one on-action are visible in one place. The ticket decides how on-action blocks in more than one source file merge, and if a short form in the event is permitted for an event with no weight.
- [Reference checking and the set of known ids](12-reference-checking-and-the-set-of-known-ids.md): the flag declaration answers a part of its question "must flags be declared". The ticket decides what occurs for a flag with no declaration, and if variables get the same form.
