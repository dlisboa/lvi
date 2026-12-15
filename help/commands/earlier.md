# g-: earlier text state

`[count]g-`

Go back [count] text states in time. Each change has a number, in the
order that you made it. `g-` goes to the state with the next lower number,
also if it is on another branch of the undo tree. Thus `g-` reaches each
state that `u` and |<C-r>| cannot reach after a branch.

Example: `ione<Esc>` `otwo<Esc>` `u` `othree<Esc>`. Now `u` goes to "one",
and `g-` goes to "one two".

See also: |g+| |u| |:undo|
