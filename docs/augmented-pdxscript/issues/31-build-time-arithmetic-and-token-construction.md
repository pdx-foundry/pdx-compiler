# Build-time arithmetic and token construction

Type: grilling
Status: open
Blocked by: 19, 29, 30
Map: [Augmented PDXScript](../map.md)

## Question

Which operations can authors use inside `@[ ... ]`, tokens and quoted text? Trace `@[ $base_cost$ * $level$ ]`, `@[ $level$ + 1 ]`, `$ID$_$level$` and `"$name$ $level$"` in [Eleven Seconds Early](../echo.pdx). Show how to double a cost at each level.

Specify precedence, conversions, rounding, overflow, division by zero and whether arithmetic can occur inside a token. Decide when the compiler evaluates math and when Stellaris receives native inline math. Show the diagnostic when substitution produces more than one token and how to preserve literal localization references.
