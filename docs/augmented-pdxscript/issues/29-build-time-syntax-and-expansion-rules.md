# Build-time syntax and expansion rules

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 19, 41, 42
Map: [Augmented PDXScript](../map.md)

## Question

Where can each build-time form appear, and in what order does the compiler expand nested forms? Combine [Macro declarations and invocation](41-inline-script-declarations-and-invocation.md) and [Iteration and conditional compilation](42-iteration-and-conditional-compilation.md) into a grammar for module items, block entries and lists of bare values. Specify delimiters, comments and how an author writes a literal that resembles a substitution.

Trace `!{$ID}_!{$level}`, `"!{$name} !{$level}"` and the localization reference `$tech_space_science_1$` in [Eleven Seconds Early](../echo.pdx). Distinguish compiler variables, native parameters and localization references. Show how a build setting differs from a dotted game id. Account for `$choice.reward` and nested type arguments in [A Signal in the Dust](../mapped-event-options.pdx). Leave arithmetic details to [Build-time arithmetic and token construction](31-build-time-arithmetic-and-token-construction.md).

## Answer

Use [Build-time generation](19-build-time-generation.md). Write script directly in macro bodies. The compiler expands `study! = tech_echo_1`. Stellaris processes `inline_script = ...` at game load.

1. Use one expression language. Moving a comparison from a condition to a macro argument preserves its meaning.
2. Give each variable reference one spelling across expressions.
3. Keep literal tokens literal. Declaring a binding must never change the meaning of an existing game id.
4. Preserve native PDXScript, including script parameters, localization substitutions and inline math.

Separate parameters and type arguments with commas. Allow a trailing comma in either list. Ordinary PDXScript blocks use no comma separators. Allow whitespace inside expressions and `#` comments between tokens. Ignore substitutions in comments.

### Values and interpolation

Follow the [Sass model for variables](https://sass-lang.com/documentation/variables/) and [interpolation](https://sass-lang.com/documentation/interpolation/). A variable reference retrieves a typed value. A build-time expression computes a typed value. Interpolation always constructs a string or token, even when it contains only one reference.

| Source with `$level` bound to the integer 2 | Result |
| --- | --- |
| `value = $level` | Integer 2 |
| `value = ($level + 1)` | Integer 3 |
| `value = "!{$level}"` | String `"2"` |
| `value = tech_echo_!{$level}` | Token `tech_echo_2`, checked against the game id kind required at the use |

Keep this distinction even for a single interpolation. It avoids [HCL's special case for single interpolations](https://github.com/hashicorp/hcl/blob/main/hclsyntax/spec.md#template-interpolation-unwrapping). Like [Rust's paste macro](https://docs.rs/paste/latest/paste/), token construction can supply the name of a new definition.

In [A Signal in the Dust](../mapped-event-options.pdx), the trigger and the reward entries retain their structure when supplied as whole values. In [Eleven Seconds Early](../echo.pdx), multiplying the base cost by the level produces a number. Inserting the level into a technology id constructs a token. Inserting it into the display name constructs a string.

Game ids can appear as literals in expressions. In `if! $tech == tech_space_science_1`, the right operand remains a literal even if a binding named `$tech_space_science_1` exists. An unknown variable such as `$tehc` is an error. Stellaris retains its own `$AMOUNT$` parameters, `$tech_space_science_1$` localization references and `@[ ... ]` arithmetic.

### Writing expressions

- Declare and reference compiler variables with `$`. Write `macro study($tech: technology)` and call it with `study! = { tech = tech_echo_1 }`. Named argument keys stay bare. Use `$ID` for the call label. Use `$config.base_cost` for a build setting and `config.base_cost` for a literal token.
- Use `!{...}` to interpolate an expression in text or a token. Write `\!{` for a literal `!{`. A technology with `$ID` equal to `tech_echo` and `$level` equal to 2 gets the id `tech_echo_2` from `!{$ID}_!{$level}`. With `$name` equal to `"Echo Cartography"`, the string `"!{$name} !{$level}"` supplies `Echo Cartography 2`.
- Enclose a compound expression in parentheses when it supplies a PDXScript value, as in `cost = ($base_cost * $level)` and `level = ($level + 1)`. A single reference such as `tier = $level` needs no parentheses. Conditions, loop headers and interpolation already delimit expressions.
- In quoted text, `"Level $level"` stays literal. Write `"Level !{$level}"` for compiler interpolation. In localization, `"Level $LEVEL$"` passes the substitution to Stellaris.

The same comparison works in `if! $tech == tech_space_science_1 { ... }` and in a Boolean argument such as `special = ($tech == tech_space_science_1)`.

```pdx
macro reward_options(
    $trigger: trigger<country>,
    $options: entries<token, RewardOption>,
) {
    for! $key, $choice in $options {
        option = {
            name = {
                key = signals_in_the_dust_signal.1.!{$ID}_!{$key}
                english = $choice.name
            }
            trigger = $trigger
            add_resource = $choice.reward
        }
    }
}
```

### Placement

Write `macro`, `type`, `module` and `output_name` directly in a module. A call, loop or condition can produce game definitions at module level, entries in a block or bare values in a list. Each form produces zero or more complete items. For example, put a condition around `cost = 2000`. Reject `cost = if! ...`.

```pdx
prerequisites = {
    tech_space_science_1
    if! $config.advanced { tech_automated_exploration }
    for! $tech in $additional { $tech }
}
```

Resolve macro names and module paths before expansion. Reject `study_!{$category}! = $tech`. Authors can generate game ids, script keys and call labels. In `$ID: ladder! = { ... }`, the label comes from the current call and the macro name is fixed.

### Calls and collections

Write the names of supplied arguments directly in the call. Reject a loop, condition or macro call that generates named arguments. Check missing, unknown and duplicate arguments before expansion. A collection argument can contain calls, loops and conditions. Expand its contents in source order before the receiving macro iterates over it.

```pdx
grants.1: funding_options! = {
    programs = {
        tech_space_science_1 = "Deep Space Surveys"
        if! $config.advanced {
            tech_automated_exploration = "Automated Exploration"
        }
    }
    grants = {
        equipment = { name = "Equipment" reward = { alloys = 100 } }
        staff = { name = "Staff" reward = { unity = 50 } }
    }
}
```

Both builds supply `programs` and `grants`. With `$config.advanced` disabled, the two grants produce two options. Enabling it adds a second program and gives four options. Moving the condition outside `programs` to control whether the argument exists is an error.

### Grammar of the added forms

Each loop or conditional body takes the item kind of its enclosing context. A macro body supplies items at the call site. Ordinary PDXScript keeps its existing grammar. The rules below use `*` for repetition and `?` for an optional part.

```ebnf
module       = (declaration | game_item | expansion)*
declaration  = macro | type_declaration | module_selection | output_name
macro        = "pub"? "macro" name "(" parameters? ")" body
parameters   = parameter ("," parameter)* ","?
parameter    = variable (":" type)? ("=" value)?
type_declaration = "pub"? "type" name "=" "{" (name ":" type)* "}"
type         = path ("<" type ("," type)* ","? ">")?
path         = name ("::" name)*
variable     = "$" name
reference    = variable ("." name)*
interpolation = "!{" expression "}"

body         = "{" (game_item | entry | bare_value | expansion)* "}"
collection   = "{" (entries | values) "}"
entries      = (entry | expansion)*
entry        = key operator value
values       = (bare_value | expansion)*
bare_value   = non_block_value
expansion    = call | loop | conditional | "break!" | "continue!"
call         = (label ":")? path "!" "=" (non_block_value | arguments)
label        = token | reference
arguments    = "{" (name "=" value)* "}"
value        = non_block_value | block
non_block_value = scalar | native_math | reference | "(" expression ")"
loop         = "for!" binding ("," binding)? "in" input body
binding      = variable | "_"
input        = collection | expression (".." | "..=") expression | reference
conditional  = "if!" expression body ("else_if!" expression body)* ("else!" body)?
```

Read `block` according to the receiving field or parameter. A collection contains entries or bare values. Native script can mix item kinds where the game permits it. A quoted string or unquoted token can contain interpolation. Nested type arguments close one level at a time, as in `entries<token, entries<resource, number>>`. The rules for `break!` and `continue!` still require a loop at the same script block level within the same macro.

### Expansion order

1. Check build-time names, types and syntax in all branches and loop bodies, including empty loops.
2. At each selected call, resolve supplied expressions in the caller. Bind the label and apply omitted defaults in declaration order under [Macro declarations and invocation](41-inline-script-declarations-and-invocation.md).
3. Expand selected items in source order. Finish each nested call or iteration before continuing with the next item. Apply the loop control rules from [Iteration and conditional compilation](42-iteration-and-conditional-compilation.md).
4. Place generated items at the call site. Keep generated text as data, even when it resembles a compiler instruction. Collect selected game definitions before checking references.

In [Eleven Seconds Early](../echo.pdx), expand the first technology, then the recursive call with `previous = !{$ID}_!{$level}` and `level = ($level + 1)`. Both use the caller's values. Level 2 therefore requires `tech_echo_1`. Level 3 requires `tech_echo_2` and ends the recursion. In [Research grants](../research-grants.pdx), emit equipment and staff for the first program before either grant for the second.
