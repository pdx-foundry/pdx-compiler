# Augmented PDXScript

Augmented PDXScript is a language for writing Stellaris mods.

## Language

A **module** groups related mod content and can declare child modules. Each top-level module and its descendants share an output name, so a modder can split the source across files while keeping the same emitted filenames.

A **build-time loop** repeats a sequence of PDXScript entries while the compiler builds the mod. Each iteration emits its entries in place.

A **build-time variable** holds a value while the compiler builds the mod. The author can update it between iterations of a **build-time loop**.

A **named macro** is a reusable build-time rule that an author calls by name. Each call generates PDXScript entries at the place where the author writes the call.

**Current scope** (`THIS`) is the game object on which a trigger or effect runs. A conditional or `hidden_effect` keeps the enclosing block’s current scope.

**Declared scope** is the scope type a modder specifies for calls to a scripted trigger or scripted effect.

**Inferred scope** is the scope requirement derived from the contents of a scripted trigger or scripted effect when the modder omits its **declared scope**.

An **event scope contract** is the set of scope types an event requires in its declared `FROM` slots when it fires.

An **on-action** is a named hook that the game or a script can fire. Several definitions can add events and weighted choices to the same on-action.

**Saved event target** is a named reference to a game object saved by script. A modder can declare the scope type of the objects that the target can hold.

**Flag kind** identifies which game objects a flag belongs to. A country flag and a planet flag can share a name and hold independent state.

A **game id** is the name Stellaris uses to identify an item of a given kind, such as the technology `tech_space_science_1` or the event `resonance.1`.

A **localization key** is the name Stellaris uses to look up display text in a player's language.

**Inline text** is display text that an author supplies directly in a localization field, such as a technology name or an event title.

**External id declaration** names an id supplied outside the mod and states its kind so the modder can refer to it when its definition is unavailable.

A **scope cast** is a modder’s assertion of the scope type at one use. That type applies when checking the block and has no effect in the game.

The **core library** is the part of the standard library that defines build-time types and functions for a compiler version.

The **Stellaris library** is the part of the standard library that defines the vanilla **game ids**, **localization keys**, and script signatures for a specific Stellaris version.

A **Stellaris library revision** is one edition of the **Stellaris library** for a specific game version. A correction can change the revision while the game version stays the same.

A **Stellaris library pin** is a project's explicit choice of an exact **Stellaris library revision**.

**Rule data** is the set of cwtools rules that describes which fields, values and scopes Stellaris accepts.

A **rule revision** is a snapshot of the **rule data** at a specific commit in the Stellaris config repository.

A **rule pin** is a project's explicit choice of a **rule revision**. Without a pin, the project uses the revision supplied with the tool.

A **rule override** is a project-local correction to a named part of a cwtools rule. It applies wherever the project uses that rule.

A **checked mod** is a mod with a complete output plan and no blocking errors under the active build policy. It retains permitted exceptions and uncertainties.

A **rendered mod** is the set of files and their contents ready to write or install for a **checked mod**.
