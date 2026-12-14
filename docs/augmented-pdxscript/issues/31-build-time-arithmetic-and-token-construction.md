# Build-time arithmetic and token construction

Type: grilling
Status: open
Blocked by: 19, 29, 30
Map: [Augmented PDXScript](../map.md)

## Question

Which operations can authors use in build-time expressions, including interpolation in tokens and quoted text? Trace `($base_cost * $level)`, `($level + 1)`, `!{$ID}_!{$level}` and `"!{$name} !{$level}"` in [Eleven Seconds Early](../echo.pdx). Show how to double a cost at each level.

Specify precedence, conversions, rounding, overflow and division by zero. Apply [Build-time syntax and expansion rules](29-build-time-syntax-and-expansion-rules.md) to `tech_echo_!{$level + 1}` and `"Level !{$level + 1}"`. Which values can form part of a token or a string? Show the diagnostic when interpolation would produce more than one token. Keep native `@[ ... ]` arithmetic and `$tech_space_science_1$` localization references intact.
