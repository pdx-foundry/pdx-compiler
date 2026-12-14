# Macro declarations and invocation

Type: grilling
Status: resolved
Assignee: jackson
Blocked by: 16, 19
Map: [Augmented PDXScript](../map.md)

## Question

How does a macro bind arguments and find names? Compare `study! = tech_echo_1`, a named argument block and `tech_echo: ladder! = { ... }` in [Eleven Seconds Early](../echo.pdx). Specify when a label is required, how `$ID` binds in nested calls and how omitted, duplicate and unknown arguments are diagnosed. Trace the defaults for `level` and `previous`.

Specify visibility for macros and named types, including `pub`, calls such as `echo::ladder!`, private names in the defining module and collisions. Show how a native `inline_script = { ... }` and a macro can coexist. Keep the module selection and output rules from [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).

## Answer

### Macros and inline scripts

Declare a macro with `macro` and call it with `!`. The compiler expands each call in place. In [Eleven Seconds Early](../echo.pdx), either call below generates the same option entries.

```pdx
macro study($tech: technology) {
    trigger = { NOT = { has_technology = $tech } }
    give_tech_option_or_progress_effect = { TECH = $tech }
}

study! = tech_echo_1
study! = { tech = tech_echo_1 }
```

A native inline script can share the name. The compiler leaves `inline_script = { script = study TECH = tech_echo_1 }` for Stellaris to expand from `common/inline_scripts/study.txt` at game load.

### Arguments

Braces after a call enclose named arguments in any order. Declare parameters with `$` and write argument names without it. The argument names are fixed. Collection contents can vary under [Build-time syntax and expansion rules](29-build-time-syntax-and-expansion-rules.md).

Use `= { }` to supply no arguments. It works for a macro with no parameters and for a macro where all parameters have defaults.

| Declared parameters | Accepted calls |
| --- | --- |
| `macro bonus()` | `bonus! = { }` or `bonus! = yes` |
| `macro bonus($enabled: bool = no)` | `bonus! = { }` uses `no`. Both `bonus! = yes` and `bonus! = { enabled = yes }` pass `yes`. |
| `macro grant($reward: entries<resource, number>)` | `grant! = { reward = { energy = 100 minerals = 50 } }` |
| `macro grant($energy: int, $minerals: int = 0)` | `grant! = { energy = 100 }` or `grant! = { minerals = 50 energy = 100 }` |

Only a macro with zero declared parameters accepts `= yes` as shorthand for an empty call. Prefer `= { }` because adding an optional Boolean parameter can change the meaning of `= yes`. With exactly one declared parameter, a single non-block value supplies that argument. Always name block arguments. With multiple parameters, name every supplied argument even if only one is required.

A parameter is optional only if it declares a default. Native conditional parameters remain available in scripted triggers and effects. Report a missing required argument at the call, an unknown name at that name and a duplicate at its second occurrence with a link to the first.

### Call labels and defaults

Require a call label exactly when the declaration references `$ID`. Include references in inactive branches and in defaults, even if the caller overrides the default. Reject unused labels and parameters named `$ID`.

Bind the label first. Evaluate defaults for omitted arguments in declaration order. A default can use `$ID`, earlier parameters and build settings. Reject references to the parameter itself or to later parameters.

```pdx
macro ladder($icon: technology = !{$ID}_1) { ... }
tech_echo: ladder! = { }   # icon = tech_echo_1
```

Each call binds its own label. In [Eleven Seconds Early](../echo.pdx), `tech_echo: ladder!` supplies the initial label and omits `level` and `previous`. The recursive call explicitly forwards the label with `$ID: ladder!`. It passes `level = ($level + 1)` and `previous = !{$ID}_!{$level}`. Both arguments use the outer call's values. An unlabeled nested call inherits no label.

| Generated technology | `level` | `previous` |
| --- | --- | --- |
| `tech_echo_1` | 1 | `tech_space_science_1` |
| `tech_echo_2` | 2 | `tech_echo_1` |
| `tech_echo_3` | 3 | `tech_echo_2` |

### Names and visibility

- Macros and named types are private to their module by default. Allow forward references. An unqualified name refers to a declaration in the current module. Parent and child modules have no implicit access to each other's private names.
- Use `pub` for access from another module. Qualified paths start at the project root, as in `echo::technologies::ladder!` and `echo::rewards::Reward`. Use `root::` for public declarations in the entry file. There are no imports or relative paths.
- Resolve names in a macro body in its defining module. If `research` calls `echo::ladder!`, a private `helper!` in the body refers to the helper in `echo`, even if `research` declares its own helper. A public macro can use private types internally. Named types in its public signature must be public.
- Macros, types and values have separate namespaces. Reject duplicate declarations in the same namespace and scope. Match module, macro, type and parameter names exactly, including case. For `study($tech)`, both `Study! = tech_echo_1` and `study! = { TECH = tech_echo_1 }` are errors. Keep native game id rules for each kind.
- Recommend `PascalCase` for named types and `snake_case` for macros and parameters. These are style conventions.

Only `module = ...` selects modules. Calls preserve module order and emit into the calling module. For example, technologies generated by a call to `echo::ladder!` in a top-level `research` module go to `common/technology/research.txt` by default. See [Feature-oriented source files and project layout](16-feature-oriented-source-files-and-project-layout.md).
