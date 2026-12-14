# Command-line analysis queries

Type: grilling
Status: open
Blocked by: 23
Map: [Augmented PDXScript](../map.md)

## Question

How can a modder or coding agent get diagnostics, look up definitions and references, and ask which fields and scopes are valid without running an editor?

Specify the command forms, project and build selection, machine-readable results and exit codes. Decide how to select a symbol by name and kind or by source position. Show how to distinguish no matches, incomplete analysis and an invalid request.

Use two examples. Find the source of the generated technology `tech_echo_2` and ask which effects are valid inside the `from` block of a ship event. Use the same analysis as the language server.

Inputs include [Language server features for the first version](23-language-server-features-for-the-first-version.md) and [Engine architecture shared by the compiler and the language server](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md).
