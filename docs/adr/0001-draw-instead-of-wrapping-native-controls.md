# Draw controls with GPUI instead of wrapping native ones

We recreate every platform's controls with GPUI elements rather than
wrapping the real native controls, as SWT does. Years of maintaining a large
SWT application showed what wrapping costs: the same code behaves
differently per platform (events such as clicks arrive differently at
different times), apps collect platform-specific hacks to behave alike, and
there is no GPU rendering. Drawing ourselves gives one code path, behavior
that is the same in every look, GPU rendering, and the ability to preview
any look on any machine in a debug build (Adwaita on a Mac, for example),
which SWT can't do.

## Consequences

We rebuild each control ourselves, including what native controls give for
free: accessibility, text input and system services. We accept that cost
for now and will decide how to handle it later.
