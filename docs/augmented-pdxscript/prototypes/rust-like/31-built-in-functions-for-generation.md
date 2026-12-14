# Built-in functions for generation

Historical draft. See the [current map](https://linear.app/yeager-j/issue/PDX-1/map-augmented-pdxscript).

## Question

Which built-in functions does the first release need, and what are their signatures and results? Start with a ladder that constructs ids, a cost helper that doubles a cost per level, and a table that supplies grant names. Decide which operations are covered by operators or author-written helpers. For each required built-in, specify accepted inputs, conversions, and errors, including what happens when a number is joined to text. Token construction belongs to `pdx(...)`.

Use `concat(prefix, "_", level)` for a string, `concat(title, " ", level)` for a technology name and `base * pow(2, level)` as test cases. The grammar has no `**` operator. Invalid inputs produce build diagnostics.
