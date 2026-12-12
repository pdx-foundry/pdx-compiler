# Localization next to the definition

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 08, 14
Map: [Augmented PDXScript](../map.md)

## Question

How does an author write display text next to the definition that it belongs to, and what does the compiler emit?

Decide:

- The syntax for a name, a description, and other text slots (event titles, option names, tooltips) inside a definition.
- How the localization key is derived from the id, and when an author can pin a key.
- How more than one language is written, and what occurs for a language with no text.
- How inline text lives together with hand-written `.yml` localization files in the same mod.
- How `$KEY$` references, `[Scope.GetName]` commands, and color codes inside text are written and checked.
- The emitted files (path, name, byte-order mark).

Inputs: [How a feature looks in the augmented language](08-how-a-feature-looks-in-the-augmented-language.md), [Id minting from a mod prefix](14-id-minting-from-a-mod-prefix.md), and the SDK page `concepts/localization.mdx`.

## Answer

All localization fields use the same forms, including added fields such as a technology's name. An unquoted value refers to an existing localization key. A quoted value supplies inline text, even when its spelling matches a known key. A language block supplies text by language.

For an event, `title = tech_name` writes that key in the emitted event. For a technology with the id `tech_resonance`, `name = tech_name` emits the localization entry `tech_resonance:0 "$tech_name$"`. Stellaris reads the technology's own key and displays the referenced text.

A conditional event description keeps its native block and trigger. Its nested `text` field accepts the same three forms. For example, replacing `text = aquatics.5.desc.1` with `text = "The ocean answers."` changes the displayed words while preserving the condition.

Quoted localization values are an exception to the superset rule. To preserve a reference when bringing an event into the augmented language, write `title = resonance.1.name` in place of `title = "resonance.1.name"`.

A quoted string supplies English text. A language block can supply any supported language, including French alone. The compiler emits only the translations the author supplies.

Hand-written localization files can add translations for keys used inline. Within one localization layer, if two sources supply different text for the same key and language, report both source locations.

Generated keys follow the game id and the field. Technology `tech_resonance` uses `tech_resonance` for its name and `tech_resonance_desc` for its description. Event `resonance.1` uses `resonance.1.name` for its title and `resonance.1.desc` for its description. Editing text or moving a source file preserves these keys.

Event options take positional suffixes (`.a`, `.b`, and so on). Inserting or reordering an option can change which choice a translation describes. An author can pin the exact key with `name = { key = resonance.1.listen english = "Listen." }`. Reordering then preserves the key.

Authors write Stellaris markup directly in inline text. Emit color codes, scope commands, and substitutions as written. Check a `$KEY$` reference when it can be identified as a localization key. Preserve game-supplied substitutions and scope commands when the compiler lacks enough information to check them.

A field that writes a key in the emitted script accepts an exact key pin, including event titles, options, and tooltips. An unpinned tooltip uses a field-based key such as `tech_resonance.custom_tooltip`, with numeric suffixes for repeated tooltips. A pin on a slot whose key Stellaris fixes is an error.

When a fixed-key slot refers to another key, emit the linking entry in each language in which the referenced key is defined. If a technology refers to its own name key, check that the key exists and emit no linking entry.

If an external key is declared but its languages are unknown, report an error at a field that needs a linking entry. The author can supply the languages explicitly, for example `name = { french = "$other_mod_name$" }`. A field that writes the key directly, such as `title = other_mod_name`, needs only the key declaration.

Generated localization uses the feature's output name. For example, feature `resonance` writes French entries to `localisation/french/resonance_l_french.yml`. Start with a UTF-8 byte-order mark and the language header, then write entries sorted by key. If a hand-written file supplies identical text for the same key, language, and layer, keep the hand-written entry and omit the generated duplicate.
