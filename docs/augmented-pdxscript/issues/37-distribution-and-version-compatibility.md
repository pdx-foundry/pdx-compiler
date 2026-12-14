# Distribution and version compatibility

Type: grilling
Status: open
Blocked by: 20, 21, 24
Map: [Augmented PDXScript](../map.md)

## Question

How do authors install and update the compiler, standalone language server and editor plugins, and how do they know which versions work together and with their Stellaris version?

Decide which platforms and release channels to support. Specify how a plugin identifies a compatible server, obtains and verifies the matching executable, and handles an unavailable download. Keep the delivery choices in [Editor plugins and life next to existing tools](24-editor-plugins-and-life-next-to-existing-tools.md).

Use an author who updates the editor plugin but keeps a local server executable and a project pinned to an older Stellaris library. Which combinations keep working, and what does the author see when an update is required?

Inputs include [Rule data supply](20-rule-data-supply.md), [Vanilla data supply](21-vanilla-data-supply.md) and [How VS Code and JetBrains attach to a language server](06-how-vs-code-and-jetbrains-attach-to-a-language-server.md).
