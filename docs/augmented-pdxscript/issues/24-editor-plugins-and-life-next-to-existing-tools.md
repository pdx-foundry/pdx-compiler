# Editor plugins and life next to existing tools

Type: grilling
Status: resolved
Assignee: jackson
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
- How each client presents the read-only declarations and expansion previews agreed in [Language server features for the first version](23-language-server-features-for-the-first-version.md). Account for the client's support for rename and scope hints.

Inputs: [How CWTools and Paradox Language Support work today](03-how-cwtools-and-paradox-language-support-work-today.md), [How VS Code and JetBrains attach to a language server](06-how-vs-code-and-jetbrains-attach-to-a-language-server.md), and [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).

## Answer

Both plugins provide editing features only in `.pdx` files. The shared language server checks the whole project, including hand-written game script. This distinction lets authors migrate a mod one file at a time.

### Editing and project-wide operations

Start Rename and Find References in a `.pdx` file. Both operations can reach hand-written project files. For example, renaming the country flag `echo_heard` in [Eleven Seconds Early](../echo.pdx) also updates this use.

```pdx
# events/legacy.txt
trigger = { has_country_flag = echo_heard }
```

Include unsaved edits in the analysis. Refuse the entire rename before changing any file if the server cannot safely identify and update every affected use. Apply the [rename rules](23-language-server-features-for-the-first-version.md#rename-and-formatting) in both editors.

Leave completion, hover, formatting and live inline diagnostics in `.txt` files to CWTools or Paradox Language Support. Show compiler errors in hand-written files with clickable source locations in the editor's Problems panel. If the editor also adds inline errors there, use a separate compiler results view for those files.

### Other tools

If the plugin detects another tool handling the same `.pdx` file, show a dismissible warning and explain how to correct the file association. Never disable another plugin or change its settings automatically.

An existing tool can flag `has_technology = tech_echo_2` in a hand-written event because it cannot see the recursive expansion of `tech_echo: ladder!` that generates the technology. Document this limitation. Authors can open the emitted mod in a separate window to inspect the complete script with their existing tools. Emit valid Stellaris script. Do not generate temporary definitions or guarantee that other tools report no errors.

### Clients and server delivery

| Editor | Client | Language server |
| --- | --- | --- |
| VS Code | Use `vscode-languageclient`. | Bundle the matching executable in each platform package. |
| JetBrains 2026.1.4 or later | Use the built-in language server client. No LSP4IJ dependency. | Offer to download the matching executable on first use. |

Both plugins start the standalone server over standard input and output. Neither requires a separate compiler installation. Let authors select an executable by path. Check compatibility at startup. Refuse an incompatible server, explain the mismatch and offer the matching version. See [Distribution and version compatibility](37-distribution-and-version-compatibility.md).

### Colors, hints and read-only tabs

Ship one TextMate grammar in both plugins so syntax colors work even when the server cannot start. Add semantic colors by default when analysis is available. Show the current scope on hover. Keep inline scope hints off by default and let authors enable them.

Open vanilla declarations and expansion previews in ordinary read-only editor tabs. Keep the contents in memory and support syntax colors, search and copy. When vanilla source is unavailable, show the facts from the selected Stellaris library. Refresh an open expansion preview as the author edits. If expansion fails, show the error and clearly mark any previous result as stale.
