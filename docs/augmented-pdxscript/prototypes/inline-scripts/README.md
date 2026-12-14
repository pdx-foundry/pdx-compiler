# Build-time inline scripts (historical experiment)

See [Build-time generation](https://linear.app/yeager-j/issue/PDX-20/build-time-generation) for the current examples.

[Try the same examples with named templates](templates/README.md) to
compare how the source reads without `each`, `require` or `emit`.

These two design examples explore how far templates can go without a
general-purpose build language. The compiler cannot build them yet.

- [Eleven Seconds Early](echo.pdx) generates options and a technology ladder.
- [A Signal in the Dust](mapped-event-options.pdx) generates twelve options
  for three empire kinds.

## Eleven Seconds Early

Compare [the original demo](../rust-like/echo.pdx) with [the rewrite](echo.pdx).

### How to read the proposed syntax

- `when! config.debug` includes its contents only in a debug build. The
  `trigger` blocks inside options still run in Stellaris.
- `build!` expands `emit` once per `each` row, in source order. The use
  `has_technology = $TECH$` tells the editor to offer technology IDs at
  `TECH =` in each row. A bad ID points back to that row.
- `inline_script!` expands a named template at the call site. A plain
  `inline_script` call remains available for Stellaris to resolve at game load.
- An inclusive `range` repeats the rows for each value. In the ladder,
  each level produces one row with its own `ID`. The compiler substitutes
  the numbers in `@[ $BASE$ * $LEVEL$ ]` and evaluates the product.
- `$PREVIOUS.ID|tech_space_science_1$` reads the preceding row's `ID`.
  The fallback applies only on the first row of this expansion. A misspelled
  field is an error. The previous row never carries over to another call.

Only names bound by the template are substituted in localized text.
`"$TITLE$ $LEVEL$"` becomes `"Echo Cartography 1"` for the first row.
The description keeps Stellaris's `$tech_space_science_1$` reference.

### What the ladder tests

| Technology | Prerequisite | Cost at base 2000 |
|---|---|---:|
| `tech_echo_1` | `tech_space_science_1` | 2000 |
| `tech_echo_2` | `tech_echo_1` | 4000 |
| `tech_echo_3` | `tech_echo_2` | 6000 |

Changing only `LEVELS` to 4 should add `tech_echo_4` with prerequisite
`tech_echo_3` and cost 8000. A hand-written list of three prerequisites
would reproduce the default output but fail this test.

The ladder remains reusable across modules. Its cost formula now lives
inside the template. This example leaves open how two different templates
would share a calculation.

## A Signal in the Dust

[The rewrite](mapped-event-options.pdx) follows the SDK guide
`guides/mapped-event-options.example.ts`. Each empire kind has its own
four choices. Pairing every kind with every reward would produce 36 options.

Two additions to the Echo example generate the event.

1. Nested `each` rows inherit the outer parameters. Expand `emit` once per
   innermost row in source order. For example, `outer_nests` inherits
   `KIND = hive` and the hive condition.
2. A parameter can supply a whole block. In `trigger = $CONDITION$`, the
   block is a country trigger. Its contents stay in the event for Stellaris
   to evaluate. The compiler can check the condition once at its source.

The optional `require` block expresses three constraints from the SDK.
The template alone cannot infer them.

| Rule | Example that should fail |
|---|---|
| `once_each` requires exactly one group per listed kind and no other kinds. | Replace the machine group with a second hive group. |
| `count` requires four child rows in each group. | Delete the Outer Nests row or add a fifth choice. |
| `one_of` limits rewards to the five listed resources. | Change food to minerals, a valid resource outside this event's list. |

The row and its trigger live together. Omitting `CONDITION` or `AMOUNT`
leaves a required parameter unbound even without `require`.

### Comparison with the SDK

A temporary script expanded the rows and used the SDK serializer. The event
matched the SDK's rendered file byte for byte, and all 14 English key and
text pairs matched. Removing `require` gave the same output. The script
checked four visible options for each of the regular, hive and machine
cases. It did not run Stellaris or test editor diagnostics.
