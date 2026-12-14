# Localization files next to features

Type: grilling
Status: open
Blocked by: 15, 16, 27
Map: [Augmented PDXScript](../map.md)

## Question

Should authors be able to keep translations beside the feature that uses them? For example, can a translator supply French for `echo.2.reply` next to `src/echo.pdx` while the author keeps English inline?

```pdx
option = {
    name = { key = echo.2.reply english = "Say the words." }
}
```

Decide whether this belongs in the first release. If it does, show the source layout and emitted files. How does a module select translations, and what happens when the module is excluded or renamed? Cover replacement text, conflicts with inline text and existing hand-written files, and the effect of `output_name`.

Inputs include [Localization next to the definition](15-localization-next-to-the-definition.md), [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md) and [Reading Stellaris localization files](27-reading-stellaris-localization-files.md).
