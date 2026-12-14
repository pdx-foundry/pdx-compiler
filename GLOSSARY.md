# Augmented PDXScript

Augmented PDXScript is a language for writing Stellaris mods.

## Language

A **module** groups related mod content and can declare child modules. Each top-level module and its descendants share an output name, so a modder can split the source across files while keeping the same emitted filenames.

A **macro** is reusable script that the compiler expands at a call such as `study! = tech_echo_1`.
_Avoid_: template, inline script

An **inline script** is a native script file that Stellaris inserts at an `inline_script = ...` call when it loads the mod.

A **call label** supplies `$ID` inside a **macro**. In `tech_echo: ladder! = { ... }`, the label is `tech_echo`, and the **macro** chooses which game ids to define.

An **entries block** (`entries<K, V>`) holds key and value pairs in source order. Keys can repeat.

A **value list** holds bare values in source order, such as `{ physics society engineering }`.

A **build-time loop** (`for!`) repeats script for each pair in an **entries block**, each item in a **value list**, or each integer in a range.

A **build-time condition** (`if!`) selects the first matching branch to include in the mod. Stellaris evaluates ordinary `if` blocks during play.

An **expansion preview** shows the script the compiler generates for the selected build settings. It is read-only.

A **vanilla declaration** is a read-only description of a vanilla **game id** based on the selected **Stellaris library**. It shows the known kind, scope or signature when the original game script is unavailable.

**Current scope** (`THIS`) is the game object on which a trigger or effect runs. A conditional or `hidden_effect` keeps the enclosing block’s current scope.

A **script signature** describes the scope requirements and **script parameters** of a scripted trigger or scripted effect.

A **script parameter** is a name in a scripted trigger or scripted effect that stands for script supplied by a caller. An optional parameter can be omitted. A default supplies a replacement at a use when the caller omits the argument.

An **effect parameter** accepts actions and a **trigger parameter** accepts conditions. Their scope arguments describe where the supplied script runs. For example, `effect<planet>` accepts actions that run on a planet, even when the caller is a country.

A **token** (`token`) is a single unquoted script value that can also form part of a name. For example, `pacifist` supplies the suffix in `is_pacifist`.

A **script block argument** supplies script to a **macro**, such as a country trigger to copy into several event options.

A **string** (`string`) is character data. A string in a log field supplies a log message. A string in a localization field supplies **inline text**.

A **build-time expression** supplies a typed value when the mod is built. A variable reference can supply an entire **entries block**. A calculation can supply a technology cost.

**Build-time interpolation** (`!{...}`) inserts the result of a **build-time expression** into a **string** or **token**. For example, a level number can form part of a technology name or its **game id**.

A **declared scope** is the set of types a modder allows for one scope slot in a **script signature**. For example, the **current scope** can be a country or a planet while `FROM` must be a system.

**Inferred scope** is the scope requirement derived from the contents of a scripted trigger or scripted effect when the modder omits its **declared scope**.

An **event scope contract** is the set of scope types an event requires in its declared `FROM` slots when it fires.

An **on-action** is a named hook that the game or a script can fire. Several definitions can add events and weighted choices to the same on-action.

**Saved event target** is a named reference to a game object saved by script. A modder can declare the scope type of the objects that the target can hold.

**Flag kind** identifies which game objects a flag belongs to. A country flag and a planet flag can share a name and hold independent state.

A **dynamic flag** is a flag whose name includes the id of a game object selected by a scope expression at runtime. For example, `rebel_empire_@root` and `rebel_empire_@prev` name the same flag on a given country when `ROOT` and `PREV` refer to the same object.

A **game id** is the name Stellaris uses to identify an item of a given kind, such as the technology `tech_space_science_1` or the event `resonance.1`.

A **localization key** is the name Stellaris uses to look up display text in a player's language.

A **localization layer** groups translations by purpose. The ordinary layer supplies text for a **localization key**. The replacement layer overrides that text for the languages it supplies.

**Inline text** is display text that an author supplies directly in a localization field, such as a technology name or an event title.

A **compiler dependency** is another mod whose definitions the author makes available for reference checks.

A **dependency library** is a portable snapshot of the **game ids** and **script signatures** supplied by a **compiler dependency**.

A **descriptor dependency** names another mod that should load before this mod when both are enabled.

An **external id declaration** gives the exact **game id** and kind of an item whose definition is unavailable. It leaves the supplier unspecified.

A **scope cast** is a modder’s assertion of the scope type at one use. That type applies when checking the block and has no effect in the game.

The **core library** is the part of the standard library that defines built-in types and operations for a compiler version.

The **Stellaris library** is the part of the standard library that defines the vanilla **game ids**, **localization keys**, and script signatures for a specific Stellaris version.

A **Stellaris library revision** is one edition of the **Stellaris library** for a specific game version. A correction can change the revision while the game version stays the same.

A **Stellaris library pin** is a project's explicit choice of an exact **Stellaris library revision**.

**Rule data** is the set of cwtools rules that describes which fields, values and scopes Stellaris accepts.

A **rule revision** is a snapshot of the **rule data** at a specific commit in the Stellaris config repository.

A **rule pin** is a project's explicit choice of a **rule revision**. Without a pin, the project uses the revision supplied with the tool.

A **rule override** is a project-local correction to a named part of a cwtools rule. It applies wherever the project uses that rule.

A **checked mod** is a mod with a complete output plan and no blocking errors under the active build policy. It retains permitted exceptions and uncertainties.

A **rendered mod** is the set of files and their contents ready to write or install for a **checked mod**.
