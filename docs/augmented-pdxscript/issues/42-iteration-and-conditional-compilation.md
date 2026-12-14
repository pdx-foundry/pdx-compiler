# Iteration and conditional compilation

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 19, 41
Map: [Augmented PDXScript](../map.md)

## Question

What inputs can `for!` visit and what can `if!` test? Trace the two nested loops in [Research grants](../research-grants.pdx) with repeated keys and an empty block. Specify key and value bindings, shadowing and whether to support numeric ranges.

Compare `if! config.debug` and `if! $level$ < $levels$` in [Eleven Seconds Early](../echo.pdx). Decide which comparisons, compound conditions, `else_if!` and `else!` forms to accept. Show what gets checked in an unselected branch and what stays in the game as an ordinary trigger.

## Answer

### Loop inputs and bindings

Visit inputs in source order. Accept entries blocks and value lists inline or as macro arguments. Reject a block that mixes entries and bare values.

| Form | Bindings |
| --- | --- |
| `for! tech, program in $programs$ { ... }` | Each key and its value, including repeated keys |
| `for! tech in { tech_space_science_1 tech_automated_exploration } { ... }` | Each bare value |
| `for! level in 1..=$levels$ { ... }` | Each integer in the range |

Require the binding count shown. Use `_` to discard a binding, as in `for! tech, _ in $programs$`. There is no position index. Bind names only in the loop body. Sibling loops can reuse names. Reject duplicate names, names that hide visible bindings such as macro parameters or outer loop names, and `ID`, which is reserved for a call label.

Count up by one. `1..5` excludes 5 and `1..=5` includes it. Allow negative and dynamic integer bounds. A start greater than the end gives zero iterations. Omit descending ranges and custom steps.

### Research grants

In [Research grants](../research-grants.pdx), the outer loop binds `tech` and `program`. For each program the inner loop starts at the first grant and binds `key` and `grant`. The original two programs and two grants produce four options. Append this third row to `grants`.

```pdx
equipment = { name = "Supplies" reward = { minerals = 100 } }
```

| `$tech$` | `$program$` | `$key$` | `$grant.name$` |
| --- | --- | --- | --- |
| tech_space_science_1 | Deep Space Surveys | equipment | Equipment |
| tech_space_science_1 | Deep Space Surveys | staff | Staff |
| tech_space_science_1 | Deep Space Surveys | equipment | Supplies |
| tech_automated_exploration | Automated Exploration | equipment | Equipment |
| tech_automated_exploration | Automated Exploration | staff | Staff |
| tech_automated_exploration | Automated Exploration | equipment | Supplies |

Expand all six options. Each program's two equipment rows supply different English text for the same localization key, such as `grants.1.tech_space_science_1_equipment`. Report both source rows under [Localization next to the definition](15-localization-next-to-the-definition.md). An empty `grants = { }` runs the inner loop zero times for each program. An empty `programs = { }` never reaches the inner loop. Both produce zero options.

### Loop control

`break!` exits the innermost `for!`. `continue!` skips the rest of the current iteration of that loop. Both preserve entries already generated. Omit labels and `where` clauses.

Allow either statement inside nested build-time conditions at the same PDXScript block level as the loop body. Reject either statement outside a loop or across a macro or ordinary PDXScript block boundary. This keeps loop control from leaving a generated block incomplete.

To skip an entire option, use `continue!` before opening it.

```pdx
for! tech, program in $programs$ {
    if! $tech$ == tech_space_science_1 { continue! }
    option = { name = $program$ study! = $tech$ }
}
```

To keep the option and vary its contents, use `if!` inside it. A `continue!` here would cross the option boundary and is an error.

```pdx
for! tech, program in $programs$ {
    option = {
        name = $program$
        if! $tech$ != tech_space_science_1 { study! = $tech$ }
    }
}
```

### Conditions

Require a Boolean result. Use `yes` and `no` in PDXScript and `true` and `false` in TOML. Numbers, strings and collections have no implicit Boolean conversion.

- Allow `==` and `!=` for numbers, Booleans, strings, tokens and compatible game ids. In `$tech$ == tech_space_science_1`, a technology binding gives the literal its expected kind. Reject a comparison of a technology binding with a building binding.
- Only numbers support `<`, `<=`, `>` and `>=`. Reject record and collection comparisons.
- In decreasing precedence, use `!`, comparisons, `&&` and `||`. Parentheses override precedence. Check names and types on both sides. Skip evaluation of the right operand if the left determines the result. For example, `$count$ > 0 && @[ $total$ / $count$ ] > 100` skips division when the count is zero.
- Test `if!` and any following `else_if!` branches in order. Stop at the first match. If none match, select the optional final `else!` or emit nothing.

### Checking and expansion

Check syntax, build-time names, fields, argument types and binding rules in every branch and loop body, including empty loops. Evaluate expressions and expand calls only when reached. Check game scopes and game id references against the selected build after expansion. See [Engine architecture shared by the compiler and the language server](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md).

In [Eleven Seconds Early](../echo.pdx), with debug disabled, `if! config.debug` omits the log. A misspelled setting or a call such as `study! = 42` in that branch is still an error. A division by zero there is never evaluated. A reference to `tech_does_not_exist` there gets no game id lookup.

With three levels, `if! $level$ < $levels$` makes a recursive call at levels 1 and 2. Level 3 emits its technology and stops. All three technologies retain `potential = { has_country_flag = echo_heard }`. Stellaris evaluates this trigger during play, just as it evaluates `trigger = { has_technology = $tech$ }` after substitution in each grant option. Native `=`, `if`, `AND`, `OR` and `NOT` keep their game meaning.
