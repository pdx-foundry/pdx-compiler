# How VS Code and JetBrains attach to a language server

Type: research
Status: resolved
Blocked by: none
Map: [Augmented PDXScript](../map.md)

## Question

What does a thin editor plugin for a Language Server Protocol server need in VS Code and in JetBrains editors, and which protocol features does each editor support?

For VS Code: the parts of a client extension, how it finds or bundles the server binary for each platform, how syntax colors work (TextMate grammar, semantic tokens), and how it is published.

For JetBrains: the options to attach a server (the platform's own Language Server Protocol support, and the LSP4IJ plugin), which editions and versions each option works in and if a paid edition is necessary, which protocol features each option supports, how syntax colors work, and how the plugin is published.

End with a table of protocol features (diagnostics, completion, hover, go to definition, find references, rename, formatting, semantic tokens, code actions, inlay hints) against the two editors.

Sources: the official VS Code extension documentation, the JetBrains platform documentation, and the LSP4IJ project documentation.

## Answer

Both editors can attach to one language server over standard input and output, and both support all ten features in the table (diagnostics, completion, hover, go to definition, find references, rename, formatting, semantic tokens, code actions, inlay hints).

- VS Code: a small TypeScript extension that uses `vscode-languageclient`. A TextMate grammar gives base colors. Semantic tokens go on top. One package per platform can carry the server binary. Publish to the Visual Studio Marketplace and to Open VSX.
- JetBrains: two clients. The platform client needs no paid edition from 2025.2 and 2025.3 (unified IntelliJ IDEA), but it is not in the old Community Edition or in Android Studio. It needs 2026.1.1 or later for rename. LSP4IJ (EPL-2.0, 2024.2 or later) works in every flavour, but users must install it. The sources disagree on the open-sourcing of the platform client. Colors come from a TextMate bundle that the plugin ships.
- The binary: JetBrains has no per-platform package. Real plugins download it from GitHub releases or find it on `PATH`.

Details and sources: [findings](../research/06-editor-attachment.md)
