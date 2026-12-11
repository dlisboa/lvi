# @: play a macro

`[count]@{r}`

Run the keys in register {r}, [count] times, as if you typed them. `@@`
plays the last macro again. `@:` runs the last ex command again.

If a motion or an operator fails, the rest of the macro and its count
stop, as in Vim. Macros can call macros, up to 50 levels.

See also: |q| |macros|
