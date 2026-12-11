# Macros and repeat

|q|     `qa` records the keys you type into register `a`; `q` stops
|@|     `@a` plays register `a`; `@@` the last one; `@:` the last ex command
|.|     repeats the last change, with a new count if you give one

A macro is text in a register, in key notation. To edit one, paste it
(`"ap`), change it, and yank it back (`"ay$`).

A motion or operator that fails stops the macro, so `100@a` stops at the
end of the work.

|:normal| runs keys on each line of a range, as a macro does.
