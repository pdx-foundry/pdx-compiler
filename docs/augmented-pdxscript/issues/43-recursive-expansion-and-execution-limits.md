# Recursive expansion and execution limits

Type: grilling
Status: open
Blocked by: 19, 22, 29
Map: [Augmented PDXScript](../map.md)

## Question

What limits keep recursive expansion bounded in builds and in the editor? Recursion is supported. Set a maximum call depth for direct and indirect calls. Decide how to count total work and generated output across loops and calls.

Trace the terminating ladder in [Eleven Seconds Early](../echo.pdx), a call that never increments the level, two macros that call each other and a shallow loop that produces excessive output. Specify the diagnostic, call trace, cancellation behavior and which partial editor results remain usable. Preserve the [checked mod requirement](22-engine-architecture-shared-by-the-compiler-and-the-language-server.md).
