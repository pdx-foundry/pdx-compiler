# On-action wiring

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 17
Map: [Augmented PDXScript](../map.md)

## Question

How does an author attach an event to an on-action from the place where the event is defined, and what is checked?

Decide:

- The syntax to attach an event to an on-action next to the event, in place of a separate file in `common/on_actions/`.
- How the scopes that the on-action supplies (`THIS`, `FROM`, `FROMFROM`) are checked against the event's contract.
- How weighted random events are written.
- How contributions from many source files merge into the emitted on-action files.
- What to do with on-actions whose scopes are not known, and with custom on-actions that the mod defines (the SDK supports neither).

Inputs: [Event scope contracts](17-event-scope-contracts.md), and the SDK page `concepts/on-actions.mdx`.

## Answer

### Attaching events

Write a top-level hook block beside the event or in another module. Use the same form for ordinary and weighted entries. For example, this source adds a ship event to a vanilla hook.

```pdx
ship_event = {
    id = resonance.1
    from = system
    is_triggered_only = yes
}

on_entering_system = {
    events = { resonance.1 }
}
```

Use native `random_events` rows for weighted entries, including `0` for the chance to fire nothing. A hook can contain both lists. Several blocks can add entries to the same hook. Stellaris checks each ordinary event and makes one draw from the combined eligible weighted rows. For example, adding `random_events = { 50 = resonance.2 }` to the vanilla five-year pulse adds that row to the pool that contains `150 = 0` and `50 = situation.2000`.

### Scope checks

Check each event id in either list. Compare the hook’s recipient (`THIS`) with the event kind, and compare the scopes supplied by the hook with the slots the event declares. In the example, the hook supplies a ship, a system as `FROM`, and a country as `FROMFROM`. The event requires only the first two. For a known hook with incomplete scope data, check each known slot and report each mismatch that can be proved. [Event scope contracts](17-event-scope-contracts.md)

Declare a custom hook with the registry marker and fire it with the native effect.

```pdx
resonance_signal_found: on_action = {
    events = { resonance.1 }
}

# Inside an effect
fire_on_action = { on_action = resonance_signal_found }
```

At each call, check the supplied recipient and scope slots, including explicit `scopes` overrides, against the attached events. A call from a ship that supplies a system as `FROM` satisfies `resonance.1`. A call from a planet gives an error at the call that points to the ship event. The event declarations supply these requirements.

### Emission and order

Emit each block in `common/on_actions/<output_name>.txt` for its module, keeping each entry in source order. Within one output file, read the source from top to bottom and visit each child module at its declaration. If `module = setup` precedes `module = rewards`, entries from setup precede entries from rewards. Across separate emitted files, Stellaris applies its own load order and combines contributions. [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md)
