# Event scope contracts

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 08, 11
Map: [Augmented PDXScript](../map.md)

## Question

How does an event declare the scopes it expects, and how is each place that fires the event checked against that declaration?

Decide:

- The syntax to declare what `FROM` (and `FROMFROM`, and so on) is for an event.
- How a fire site (`country_event = { id = ... }`, an on-action, a different event) is checked: what the compiler compares, and what it does when the fire site's scopes are not known.
- If the kind of the event (`country_event`, `planet_event`) is checked against the scope at the fire site.
- The syntax of the optional top-level scope declaration for a saved event target.
- What applies to an event with no declaration (the plain PDXScript case).

Inputs: [How a feature looks in the augmented language](08-how-a-feature-looks-in-the-augmented-language.md), [Scope checking model](11-scope-checking-model.md), and the SDK pages `concepts/events.mdx` and `guides/scope-and-context.mdx`.

## Answer

- An event declares each required slot as a field on its definition, such as `from = system` or `fromfrom = country`. An event can declare `fromfrom` alone. Use each declared type to check the event body and omit the declaration from the emitted event. Inside a trigger or effect, a block such as `from = { ... }` keeps its game meaning.
- At an event call, check that the fire effect is legal in the current scope and that the referenced event has the kind the effect expects. Then compare each declared slot with the scope the call supplies. For example, when a country event runs `capital_scope = { planet_event = { id = resonance.2 } }`, the capital receives the planet event. Its natural `FROM` is the firing execution’s `ROOT`, the country. A declaration of `from = country` passes. A declaration of `from = fleet` gives an error at the call that points to the declaration.
- If the call supplies an explicit `scopes` override, check the scope it supplies for each overridden slot. When an on-action fires the event, use the recipient and scope slots supplied by that on-action.
- An omitted slot imposes no requirement on callers. A plain event with no contract still gets the usual event-kind and scope checks. If the supplied type of a required slot is unknown, continue checking the other slots and report any mismatch that can be proved.
- Declare a saved event target at the top level with `event_target = { name = signal_world scope = planet }`. The declaration emits no script. An author saves the actual object with `save_event_target_as = signal_world`. The declared type applies to saves and reads as specified in [Scope checking model](11-scope-checking-model.md).
