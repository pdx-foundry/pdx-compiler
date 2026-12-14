# How much of an option should a template own?

Historical experiment. The [current ladder](../../../echo.pdx) passes the previous technology to a recursive call. The checks below apply to the earlier examples.

This is a syntax experiment. The [earlier version](../README.md) put the
data and the instructions for expanding it inside one `build!` block.
Here the event shows the choices first. The templates follow the event.

## Optional types

All three examples spell out the parameter types. Callers write the same
PDXScript either way. For example, `study(tech: technology)` and
`study(tech)` both accept `study! = tech_echo_1`. In the shorter form,
`has_technology = $tech$` supplies the expected type.

`entries<K, V>` describes an ordered PDXScript block. Each key has type
`K` and each value has type `V`. Keys can repeat. In
[Research grants](research-grants.pdx), `entries<technology, string>`
makes `tech_space_science_1` a technology reference and
`"Deep Space Surveys"` its display text.

## Two choices with one shared mechanic

I tried four ways to add the same study to [Eleven Seconds Early](echo.pdx).

```pdx
# A named call
study_option! = { TECH = tech_echo_1 NAME = "Trace the signal." }

# A positional call
study_option!(tech_echo_1, "Trace the signal.")

# An entry in a table of studies
tech_echo_1 = "Trace the signal."

# An ordinary option with one shared part
option = { name = "Trace the signal." study! = tech_echo_1 }
```

The last one won when I gave just this choice a bonus. The new effect
goes where a Stellaris author would already put it.

```pdx
option = {
    name = "Trace the signal."
    study! = tech_echo_1
    add_resource = { unity = 25 }
}
```

The compiler expands `study!` in place. A single scalar supplies the
template's only parameter.

## Twelve choices with three shared triggers

In [A Signal in the Dust](mapped-event-options.pdx), the group is the
useful unit. Read `hive: reward_options!` as a call to the author's
`reward_options` template. The label supplies `$ID$` and introduces no
game definition. The fields inside the call supply the named arguments.
`trigger<country>` specifies the scope for the trigger block.
`entries<token, RewardOption>` lets authors choose the option keys and
requires a name and a reward for each choice.

For the Outer Nests choice, `for! key, choice in $options$` binds `key` to
`outer_nests` and `choice` to its block. The template reads its name and
reward, copies the hive trigger and constructs the localization key
`signals_in_the_dust_signal.1.hive_outer_nests`. Moving the choice keeps
that key. Stellaris evaluates the trigger during play.

The author can add a fifth choice or offer minerals. The SDK's exact
three groups, four choices per group and five allowed resources are
rules for this event. I would check them in an example test and leave
them out of the template grammar. Missing arguments, invalid resource
IDs and wrong-scope triggers still belong in the compiler.

## When iteration earns its place

- [Research grants](research-grants.pdx) pairs every program with every
  grant. A third grant adds two options in one edit. Both loops visit
  entries in written order.
- [Echo's ladder](echo.pdx) uses an inclusive range. The most tentative
  rule is `$PREVIOUS_KEY|tech_space_science_1$`. It reads the previous
  iteration's definition key, falling back to the starting technology on
  the first iteration. It applies only to a loop with one keyed definition
  per iteration. It has no effect on Stellaris's `PREV` scope.

The only new control flow is in the `if!` and `for!` headers. For example,
`if! config.debug` selects script at build time. Plain `if`, `trigger`,
`inline_script` calls and unbound localization references keep their game
meaning.

## What was checked

Removing the type annotations and named types recovered the earlier
examples. A temporary expander and the SDK serializer reproduced the twelve-option
event and English localization files byte for byte. The expanded Echo
entries matched the original design in 24 combinations of debug setting,
base cost, level count and ID/name pair. The grants example produced
four options, then six with another grant. These were expansion checks.
The compiler and editor do not implement this proposal.
