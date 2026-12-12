# Editor plugins and life next to existing tools

Type: grilling
Status: open
Blocked by: 03, 06, 16
Map: [Augmented PDXScript](../map.md)

## Question

What do the VS Code plugin and the JetBrains plugin contain, and how do they behave when CWTools or Paradox Language Support is also installed?

Decide:

- Which files each plugin claims (the new file extension only, or also plain `.txt` script files in a project of this tool).
- What occurs when a second PDXScript tool is active on the same file.
- What a user of CWTools or Paradox Language Support sees on the emitted mod. Those tools read only the emitted `.txt` files. Decide if users point them at the emitted folder, exclude it, or if the emitted files must be free of their false errors.
- How the JetBrains plugin attaches to the language server, given the edition and version limits.
- How each plugin gets the language server program (bundled, downloaded, or found on the path).
- How syntax colors are supplied for each editor.

Inputs: [How CWTools and Paradox Language Support work today](03-how-cwtools-and-paradox-language-support-work-today.md), [How VS Code and JetBrains attach to a language server](06-how-vs-code-and-jetbrains-attach-to-a-language-server.md), and [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).
