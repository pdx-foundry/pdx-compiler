# How VS Code and JetBrains attach to a language server

Ticket: [How VS Code and JetBrains attach to a language server](https://linear.app/yeager-j/issue/PDX-4/how-vs-code-and-jetbrains-attach-to-a-language-server)

Date of research: 2026-12-03. All sources were read on that date. A claim without a link comes from the line next to it.

## Short answer

- VS Code: a thin plugin is a small TypeScript extension that uses `vscode-languageclient`. It starts the server binary over standard input and output. It works in every VS Code edition. Syntax colors come from a TextMate grammar, with semantic tokens from the server on top.
- JetBrains: two ways exist. The platform has its own Language Server Protocol client. The LSP4IJ plugin is a second client. Since 2025.3, the platform client needs no paid subscription in IntelliJ IDEA. It is not in the old Community Edition or in Android Studio. LSP4IJ works in all of them. Both ways support every feature in the table below.
- The server binary must reach three platforms of user. Real projects bundle it in a per-platform VS Code package, and download it from GitHub releases for JetBrains.

## VS Code

### Parts of a client extension

- The client is a normal VS Code extension in TypeScript or JavaScript. It depends on `vscode-languageclient`. [Language Server Extension Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- The entry point makes a `LanguageClient` with an id, a name, `ServerOptions`, and `LanguageClientOptions`. `client.start()` launches the server. `deactivate` stops the client. [Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- For an existing server that uses standard input and output, set `command` to the executable path (or a name on `PATH`) and set `args`. `client.start()` runs it. [Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- `LanguageClientOptions.documentSelector` says which files the client serves. `synchronize` can watch files. [Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- Settings use the `configuration` contribution point. The client sends them to the server at start and on change. [Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- Since VS Code 1.74, the extension needs no `activationEvents` for a language it contributes. The guide keeps `onLanguage:...` only for older versions. [Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- The package on the `main` branch of the client repository is version 11.0.1. It needs VS Code `^1.91.0`. [package.json](https://github.com/microsoft/vscode-languageserver-node/blob/main/client/package.json). The Guide sample still shows `^9.0.1`. The newest version on npm was not checked.
- A real extension, tinymist, uses `vscode-languageclient ^9.0.0` and `engines.vscode ^1.97.0`. [tinymist package.json](https://github.com/Myriad-Dreamin/tinymist/blob/main/editors/vscode/package.json)

### Syntax colors

- A TextMate grammar is the base. It is JSON in VS Code. It is registered under `contributes.grammars` with `language`, `scopeName`, and `path`. The language goes under `contributes.languages` with `id` and file `extensions`. [Syntax Highlight Guide](https://code.visualstudio.com/api/language-extensions/syntax-highlight-guide)
- The grammar runs in the editor process and updates as the user types. [Syntax Highlight Guide](https://code.visualstudio.com/api/language-extensions/syntax-highlight-guide)
- Semantic tokens go on top of the grammar. They come from the language server and can appear after a short delay. [Syntax Highlight Guide](https://code.visualstudio.com/api/language-extensions/syntax-highlight-guide), [Semantic Highlight Guide](https://code.visualstudio.com/api/language-extensions/semantic-highlight-guide)
- The extension can add its own token types with `contributes.semanticTokenTypes`. It can map them to TextMate scopes with `semanticTokenScopes`, so that themes without semantic rules still color them. [Semantic Highlight Guide](https://code.visualstudio.com/api/language-extensions/semantic-highlight-guide)
- The setting `editor.semanticHighlighting.enabled` defaults to `configuredByTheme`. [Semantic Highlight Guide](https://code.visualstudio.com/api/language-extensions/semantic-highlight-guide)

### Finding or bundling the server binary

- The Language Server Extension Guide does not cover how to bundle a binary. [Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- VS Code supports one package per platform. VS Code 1.61 and later picks the package that matches. `vsce publish --target ...` makes them. Targets: `win32-x64`, `win32-arm64`, `linux-x64`, `linux-arm64`, `linux-armhf`, `alpine-x64`, `alpine-arm64`, `darwin-x64`, `darwin-arm64`, `web`. A package without `--target` is the fallback. [Publishing Extensions](https://code.visualstudio.com/api/working-with-extensions/publishing-extension)
- Example, Ruff: the extension ships a Ruff executable. It looks first in the user's Python environment, then on `PATH`, then uses the bundled one. In an untrusted workspace it uses only the bundled one. [ruff-vscode README](https://github.com/astral-sh/ruff-vscode)
- Example, tinymist (a Rust server): the `.vscodeignore` keeps `out/tinymist` and `out/tinymist.exe` inside the package. [tinymist .vscodeignore](https://github.com/Myriad-Dreamin/tinymist/blob/main/editors/vscode/.vscodeignore). The build workflow runs `yarn run package -- --target <target>` and writes `tinymist-<target>.vsix`, with an Alpine build in a Rust Alpine container. [build-vscode-others.yml](https://github.com/Myriad-Dreamin/tinymist/blob/main/.github/workflows/build-vscode-others.yml)

### Publishing

- Every extension needs a `publisher` id in `package.json`. Create the publisher on the Visual Studio Marketplace. [Publishing Extensions](https://code.visualstudio.com/api/working-with-extensions/publishing-extension)
- Tool: `@vscode/vsce`. Commands: `vsce package`, `vsce publish`, `vsce unpublish`. [Publishing Extensions](https://code.visualstudio.com/api/working-with-extensions/publishing-extension)
- Login: the page says global Personal Access Tokens in Azure DevOps are retired on 2026-12-01. That date is past. It recommends federated identity for automated publishing. [Publishing Extensions](https://code.visualstudio.com/api/working-with-extensions/publishing-extension). How tinymist publishes after this date was not checked. Its workflow still uses `VSCE_PAT`. [build-vscode-others.yml](https://github.com/Myriad-Dreamin/tinymist/blob/main/.github/workflows/build-vscode-others.yml)
- Open VSX is the registry for editors derived from VS Code. Steps: an Eclipse account, sign the Publisher Agreement, make an access token, make a namespace equal to the `publisher` field, then `npx ovsx publish`. [Open VSX wiki](https://github.com/eclipse/openvsx/wiki/Publishing-Extensions)
- The Open VSX page does not say if per-platform packages work. The tinymist workflow runs `ovsx publish --packagePath` on each per-platform `.vsix`, which shows that it does. [build-vscode-others.yml](https://github.com/Myriad-Dreamin/tinymist/blob/main/.github/workflows/build-vscode-others.yml)
- Biome publishes to both registries. It names Open VSX for VSCodium users. [biome-vscode README](https://github.com/biomejs/biome-vscode)

## JetBrains

### Option A: the platform's own client

- It is an extension of the commercial IDEs. Plugins that use it do not work in the IntelliJ IDEA open source builds or in Android Studio from Google. [SDK: Language Server Protocol](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)
- Public in: IntelliJ IDEA, WebStorm, PhpStorm, PyCharm, DataSpell, RubyMine, CLion, DataGrip, GoLand, Rider, RustRover. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)
- The plugin must target 2023.2 or later. The 2.x Gradle plugin needs 2023.3 or later. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)
- `plugin.xml` must contain `<depends>com.intellij.modules.lsp</depends>`. The page also shows `<depends>com.intellij.modules.ultimate</depends>`. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)
- Is a paid edition needed? Not now.
  - From 2025.2, the LSP API stays on in IntelliJ IDEA Ultimate with no licence. [JetBrains forum](https://platform.jetbrains.com/t/lsp-api-available-in-intellij-idea-ultimate-2025-2-without-paid-subscription/2284)
  - The implementation stays closed source, but it is free for third-party plugins. [JetBrains blog, 2025-09](https://blog.jetbrains.com/platform/2025/09/the-lsp-api-is-now-available-to-all-intellij-idea-users-and-plugin-developers/)
  - From 2025.3, one unified IntelliJ IDEA replaces Community Edition and Ultimate. The blog says LSP support stays available to everyone. [JetBrains blog, 2025-09](https://blog.jetbrains.com/platform/2025/09/the-lsp-api-is-now-available-to-all-intellij-idea-users-and-plugin-developers/). The unified FAQ lists "An LSP API for extended language support" among the free features. [Unified IDE FAQ](https://lp.jetbrains.com/intellij-idea-unified-faq/)
  - Since 2025.1, unified PyCharm has it without a Pro subscription. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)
  - The old Community Edition 2025.2 and earlier has no LSP. [JetBrains blog, 2025-09](https://blog.jetbrains.com/platform/2025/09/the-lsp-api-is-now-available-to-all-intellij-idea-users-and-plugin-developers/)
- The forum advice for plugin authors: target IntelliJ IDEA 2025.2.1 or later, and make the LSP module an optional dependency, so that Community users get a graceful fallback. [JetBrains forum](https://platform.jetbrains.com/t/lsp-api-available-in-intellij-idea-ultimate-2025-2-without-paid-subscription/2284)
- Change in progress. JetBrains is open-sourcing the client. The work is planned for the 2026.1.4 stable build, not only 2026.2. Android Studio support may arrive earlier than 2026.2. The API is renamed: `LspServer` becomes `LspClient`, and `LspServerSupportProvider` becomes `LspIntegrationProvider`. [JetBrains blog, 2026-06](https://blog.jetbrains.com/platform/2026/06/open-sourcing-the-lsp-client-api-in-intellij-idea-2026-2/). The SDK page already uses the new names for 2026.1.4 and later, and keeps the old names for older builds. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html). The same SDK page still says that the integration is not in open source builds and Android Studio. The two sources conflict on today's state.
- The 2026 blog says: if a plugin uses LSP4IJ or a custom client, do not move just for the sake of it. Check the minimum IDE version, Android Studio support, feature coverage, customization hooks, and remote needs. [JetBrains blog, 2026-06](https://blog.jetbrains.com/platform/2026/06/open-sourcing-the-lsp-client-api-in-intellij-idea-2026-2/)
- Minimal code: implement `LspIntegrationProvider.fileOpened()`, start a `ProjectWideLspClientDescriptor` for supported files, register it in the `com.intellij.platform.lsp.integrationProvider` extension point, and implement `createCommandLine()`, for example `GeneralCommandLine("foo", "--stdio")`. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)
- Limits stated by JetBrains: LSP is "an added value", not a replacement for the custom language API. The custom language API gives wider IDE integration. Think about OS dependence of the server, breaking changes, and a user-set binary path. [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)

### Option B: LSP4IJ

- LSP4IJ is an LSP client "compatible with all flavours of IntelliJ". It needs IntelliJ IDEA 2024.2 or later. The project tries to support the last four major releases. It needs Java 17 or later. [LSP4IJ README](https://github.com/redhat-developer/lsp4ij)
- The Marketplace listing says the latest release is 0.30.2 (published 2026-11-30), built for 2024.2 (build 242) and later, with no upper limit. It has about 1.67 million downloads. [Marketplace API for plugin 23257](https://plugins.jetbrains.com/api/plugins/23257/updates?size=3), [plugin data](https://plugins.jetbrains.com/api/plugins/23257)
- License: Eclipse Public License 2.0. [LSP4IJ README](https://github.com/redhat-developer/lsp4ij)
- How a plugin depends on it: put `<depends>com.redhat.devtools.lsp4ij</depends>` in `plugin.xml`. Declare a `server` with a `factoryClass` and a `languageMapping`, `fileTypeMapping`, or `fileNamePatternMapping` under the extension namespace `com.redhat.devtools.lsp4ij`. A server runs through a `ProcessStreamConnectionProvider` (the guide recommends `OSProcessStreamConnectionProvider`). [Developer Guide](https://github.com/redhat-developer/lsp4ij/blob/main/docs/DeveloperGuide.md)
- The user must install the LSP4IJ plugin. The Lumos plugin tells users to install it from the Marketplace. [Lumos docs](https://docs.lumos-lang.org/editors/intellij/)
- Users can add a server without any plugin ("user-defined language server"). [UserDefinedLanguageServer.md](https://github.com/redhat-developer/lsp4ij/blob/main/docs/UserDefinedLanguageServer.md)
- LSP4IJ keeps TextMate colors when you use `fileNamePatternMapping`. A `fileTypeMapping` overrides them. [Developer Guide](https://github.com/redhat-developer/lsp4ij/blob/main/docs/DeveloperGuide.md)
- The Developer Guide does not cover bundling a server binary. [Developer Guide](https://github.com/redhat-developer/lsp4ij/blob/main/docs/DeveloperGuide.md)

### Syntax colors in JetBrains

- The bundled TextMate Bundles plugin (`org.jetbrains.plugins.textmate`) gives syntax colors from TextMate bundles for any file type. Users add bundles in settings. [IntelliJ IDEA help: TextMate](https://www.jetbrains.com/help/idea/textmate.html), [plugin.xml in intellij-community](https://github.com/JetBrains/intellij-community/blob/master/plugins/textmate/plugin/resources/META-INF/plugin.xml)
- A plugin can ship a bundle itself. The extension point is `com.intellij.textmate.bundleProvider`, with the interface `TextMateBundleProvider`. `getBundles()` returns a name and a path for each bundle. `getExtensions()` can list file extensions for lazy loading. [intellij.textmate.xml](https://github.com/JetBrains/intellij-community/blob/master/plugins/textmate/resources/intellij.textmate.xml), [TextMateBundleProvider.kt](https://github.com/JetBrains/intellij-community/blob/master/plugins/textmate/src/org/jetbrains/plugins/textmate/api/TextMateBundleProvider.kt). This is in the source repository. The Plugin SDK docs have no page for it (the SDK index has no TextMate entry). [SDK index](https://plugins.jetbrains.com/docs/intellij/llms.txt)
- Semantic tokens go on top of TextMate (or the plugin language) colors, in both clients. [LSP4IJ User Guide](https://github.com/redhat-developer/lsp4ij/blob/main/docs/UserGuide.md), [SDK page](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html)

### Compare: platform client and LSP4IJ

| Point | Platform client | LSP4IJ |
|---|---|---|
| Editions | IntelliJ IDEA (unified, from 2025.3), and the paid IDEs. Not old Community, not Android Studio (SDK page; may change with open-sourcing) | All flavours, including Community and Android Studio |
| Minimum version | 2023.2 (new API names from 2026.1.4) | 2024.2 |
| Paid edition needed | No, since 2025.2 / 2025.3 | No |
| User installs extra plugin | No (built in) | Yes (LSP4IJ from the Marketplace) |
| License of the client | Closed source, free for plugins (open-sourcing announced) | EPL-2.0, open source |
| API stability | Renamed in 2026.1.4 | Own extension points; nightly builds |
| Feature breadth (see table) | Wide, and grows each release | Wide; it also lists more features such as call hierarchy and code lens |

Sources for this table: the claims above, each with its own link.

## Table of protocol features

"Since" is the first platform release with the feature. Each cell has the source named in the column note below the table.

| Feature | VS Code | JetBrains platform client | LSP4IJ |
|---|---|---|---|
| Diagnostics | Yes (push and pull) | Yes, 2023.2 (pull: 2025.1, default from 2025.2) | Yes (push, pull, refresh) |
| Completion | Yes (with resolve) | Yes, 2023.2 (resolve: 2024.2) | Yes (with resolve) |
| Hover | Yes | Yes, 2023.3.2 | Yes |
| Go to definition | Yes | Yes, 2023.2 (type definition: 2024.3.1) | Yes (also declaration, implementation, type definition) |
| Find references | Yes | Yes, 2024.2 (Find Usages) | Yes |
| Rename | Yes | Yes, 2026.1.1 | Yes (prepare and rename) |
| Formatting | Yes (also range and on type) | Yes, 2023.3 (range: 2026.1; on type: 2026.1.2, off by default) | Yes (full, range, ranges, on type) |
| Semantic tokens | Yes | Yes, 2024.2.2 (the SDK page lists `full` only) | Yes (full, range, delta) |
| Code actions | Yes | Yes, 2023.2 (quick fixes), 2023.3 (intentions), resolve 2024.2 | Yes (with resolve) |
| Inlay hints | Yes | Yes, 2025.2.2 | Yes (resolve is partial) |

Column sources:

- VS Code: diagnostics, completion, hover, definition, references, rename, formatting, and code actions are in the [Language Server Extension Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide) feature list. The [Programmatic Language Features page](https://code.visualstudio.com/api/language-extensions/programmatic-language-features) does not list inlay hints or semantic tokens. Semantic tokens are in the [Semantic Highlight Guide](https://code.visualstudio.com/api/language-extensions/semantic-highlight-guide). Inlay hints: the [VS Code API reference](https://code.visualstudio.com/api/references/vscode-api) has `registerInlayHintsProvider` and `InlayHintsProvider`. That the language client forwards inlay hints is not shown on a page that I read (the client README lists no features). It is standard in LSP 3.17, and tinymist's VS Code extension offers inlay hints settings, but this is not a proof.
- JetBrains platform client: [SDK page, Supported Features](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html).
- LSP4IJ: [LSPSupport.md](https://github.com/redhat-developer/lsp4ij/blob/main/docs/LSPSupport.md) and [User Guide, semantic tokens](https://github.com/redhat-developer/lsp4ij/blob/main/docs/UserGuide.md). LSPSupport.md gives no minimum IDE version per feature. It names one: sticky lines need 2024.1 or later.

## Publishing and delivery of the server binary

### Publishing

- VS Code: Visual Studio Marketplace with `vsce`, plus Open VSX with `ovsx`. See the VS Code section above.
- JetBrains Marketplace, rules from the Plugin SDK:
  - The first upload is always manual in the web interface. [Publishing a Plugin](https://plugins.jetbrains.com/docs/intellij/publishing-plugin.html)
  - The plugin must be signed. Uploads need a personal JetBrains Account. Each version number must be new. [Publishing a Plugin](https://plugins.jetbrains.com/docs/intellij/publishing-plugin.html)
  - Later uploads can run from Gradle with `publishPlugin` and a token. Channels such as `beta` and `eap` are separate repositories. [Publishing a Plugin](https://plugins.jetbrains.com/docs/intellij/publishing-plugin.html)
  - Do not bundle libraries into the main plugin JAR. It can cause false positives in Plugin Verifier. [Publishing a Plugin](https://plugins.jetbrains.com/docs/intellij/publishing-plugin.html)
- A plugin that depends on LSP4IJ lists it as a dependency, and users get it from the Marketplace. [Developer Guide](https://github.com/redhat-developer/lsp4ij/blob/main/docs/DeveloperGuide.md)

### Delivery of the server binary: what real projects do

| Project | VS Code | JetBrains |
|---|---|---|
| tinymist (Rust server for Typst) | The binary is inside each per-platform `.vsix`. Published to the Marketplace and to Open VSX. | A plugin on LSP4IJ. A class `TinymistLanguageServerInstaller` picks a release archive by operating system and processor (Windows x64, macOS arm64 and x64, Linux x64 and arm64) and downloads it from the project's GitHub releases. The plugin builds against IntelliJ IDEA Community 2025.2 with LSP4IJ 0.17.0 and says it needs 2024.1 or later. |
| Ruff | The extension bundles the binary. It prefers the user's own install. | Not found. |
| tombi (Rust server for TOML) | Not read. | A plugin on the platform client (the README mentions the `com.intellij.platform.lsp` log category). The user must install the server first. |
| Lumos | Not read. | A plugin on LSP4IJ. It looks for the binary in `$CARGO_HOME/bin` and on `PATH`. The user can set a path. |
| Biome | Not read. Published to the Marketplace and Open VSX. | The plugin uses Biome from the project's `node_modules`, with a path setting. It lists IntelliJ IDEA Ultimate, WebStorm, PhpStorm, RubyMine. |

Sources: tinymist [VS Code package](https://github.com/Myriad-Dreamin/tinymist/tree/main/editors/vscode), [IntelliJ installer](https://github.com/Myriad-Dreamin/tinymist/blob/main/editors/intellij/src/main/kotlin/org/tinymist/intellij/lsp/TinymistLanguageServerInstaller.kt), [IntelliJ plugin.xml](https://github.com/Myriad-Dreamin/tinymist/blob/main/editors/intellij/src/main/resources/META-INF/plugin.xml), [IntelliJ build.gradle.kts](https://github.com/Myriad-Dreamin/tinymist/blob/main/editors/intellij/build.gradle.kts), [IntelliJ README](https://github.com/Myriad-Dreamin/tinymist/blob/main/editors/intellij/README.md). Ruff: [ruff-vscode](https://github.com/astral-sh/ruff-vscode). tombi: [IntelliJ README](https://github.com/tombi-toml/tombi/blob/main/editors/intellij/README.md). Lumos: [docs](https://docs.lumos-lang.org/editors/intellij/). Biome: [biome-intellij](https://github.com/biomejs/biome-intellij), [biome-vscode](https://github.com/biomejs/biome-vscode).

Observed pattern: VS Code can carry the binary inside a per-platform package, so that it works with no network. JetBrains has no per-platform package. The plugin must download the binary at first use, or find it on `PATH`. Neither the JetBrains SDK nor the LSP4IJ guide gives advice on this. The JetBrains SDK only asks the author to think about OS dependence, availability, and a user-set binary path.

## Facts not found

- Whether LSP4IJ is usable by a plugin that must run in Android Studio today, and whether the platform client reached Android Studio. The SDK page and the 2026 blog disagree on the present state.
- Which JetBrains release first contains the open-sourced client in a shipping IDE (the blog says 2026.1.4 is planned; the SDK page uses the new names from 2026.1.4). I did not verify that the build shipped.
- What the unified IntelliJ IDEA does for a plugin that needs `com.intellij.modules.ultimate`. The forum thread leaves a related question open. I did not find a statement for 2026.x.
- JetBrains Marketplace: review time, vendor rules, licence rules, and whether a paid or free plugin needs a licence field. The SDK page does not cover them.
- Whether a JetBrains plugin may download and run a binary under Marketplace policy. No rule found. Tinymist does it.
- Per-feature minimum IDE versions for LSP4IJ (only sticky lines is stated).
- Whether the language client forwards inlay hints in VS Code. Not stated on any page that I read.
- The newest `vscode-languageclient` version on npm, and the VS Code version it needs (the repository `main` shows 11.0.1 and `^1.91.0`).
- How the Visual Studio Marketplace login works in practice after the 2026-12-01 retirement of global tokens.
- Whether Open VSX accepts platform-specific packages by documented rule (only seen in practice in the tinymist workflow).
- A JetBrains plugin that ships the server binary inside the plugin ZIP (per platform or all platforms). None found.
- Which editors beyond VSCodium use Open VSX. The pages I read name only VSCodium.
- How the TextMate bundle in a JetBrains plugin is packaged and tested in practice (only the extension point and interface were read).
