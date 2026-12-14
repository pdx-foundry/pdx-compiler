# Reading Stellaris localization files

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 15
Map: [Augmented PDXScript](../map.md)

## Question

How do the compiler and language server read hand-written Stellaris localization files from the mod, its dependencies, and the game?

Decide where the reader belongs, which file forms it accepts, and how it reports and recovers from malformed entries. The reader must identify the key, language, localization layer, text, and source location so the tools can find translations and point to conflicting entries.

Input: [Localization next to the definition](15-localization-next-to-the-definition.md).

## Answer

### Shared reader

Use one Rust crate, `pdx-localization`, for the compiler, language server and library generator. Give it a relative path and file contents. Return entries and diagnostics. Each entry carries its key, language, layer, exact text and source locations. Keep identifiable incomplete entries separate from usable translations.

`pdx-project` collects files. `pdx-analysis` checks conflicts within each layer of the author's mod and points to both sources. Apply the duplicate rules in [Localization next to the definition](15-localization-next-to-the-definition.md). Preserve the original bytes of hand-written files.

Read every supported language. For game files, run the reader during explicit library generation. Checking and building use the selected [Stellaris library](21-vanilla-data-supply.md). Both Stellaris and dependency libraries record the available languages for each key and omit localized text.

### Files and languages

Read `.yml` files recursively under `localisation/`. Files under `localisation/replace/` supply replacement text. All other files in the tree supply ordinary text. Subdirectories can have any name.

Each language header applies until the next header. Allow blank lines and comments before the first header. Report entries before a header. Warn once per file if it contains multiple languages and recommend a separate file for each language.

For each section, look for its language marker in the filename. For example, `echo_l_english.yml` with the following contents supplies only English.

```yaml
l_english:
 echo.2.reply:0 "Say the words."
l_french:
 echo.2.reply:0 "Prononcez ces mots."
```

Report a build error at `l_french:` in the author's mod. Suggest moving that section to `echo_l_french.yml`. Exclude the mismatched section from reference checks and the available translations. With `echo_l_french_l_english.yml`, both sections count and only the multiple-language warning applies.

Require UTF-8 with a byte-order mark. If the mark is missing from an author's file, report a build error and offer an editor fix to add it. Continue reading for diagnostics and navigation.

### Entry syntax and recovery

Read one entry per physical line. Accept optional indentation, a key, a colon, an optional decimal version number and quoted text. Allow spaces and tabs, blank lines, whole-line comments and trailing comments. These examples show valid forms.

```yaml
l_english:
astral_planes.6100.name: "Final Escapee"
 NAME_Jackson's_Planet:0 "Jackson's Planet" #planet
 akx.9545.a:0 ""What will be, was.""
 QUEUED_NUMBER:0 "#$NUMBER$"
 echo.empty:0 ""
```

Preserve the text between the outer quotes, including interior quotes, spaces, `#` and literal `\n` sequences. Ignore version numbers when comparing translations. Indent generated entries by one space. Locate identifiable `$KEY$` references for checks and navigation. Leave color codes, icons, scope commands and game-supplied substitutions intact.

```yaml
l_english:
 echo.2.desc:0 "An unfinished transmission
 echo.2.reply:0 "Say the words."
```

Report the missing quote on the first entry. Keep `echo.2.desc` as an incomplete key and resume at the next line. The reply remains available. Malformed entries in the author's mod stop the build.

For a dependency, retain an identifiable key for reference checks but omit the broken translation from its available languages. Warn at an affected reference in the author's mod and point to the malformed entry. Omit unrelated dependency diagnostics.

### Verified in Stellaris 4.6.1

Temporary mods used technology names to test lookup in English and French. Deliberately missing names and descriptions produced diagnostics in `error.log`. The game resolved the unindented vanilla key `astral_planes.6100.name` and test entries with no indentation, a space or a tab. It skipped the file without a byte-order mark.

The game found English in `extra_l_english_suffix.yml` and in a file named for English under `french/`. It skipped unmarked test filenames. Both languages loaded in their respective game sessions from a file named for both, even when French came first.
