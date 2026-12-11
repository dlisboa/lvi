# gj: down a screen line

`[count]gj`

Move [count] screen lines down. When `'wrap'` is on, this moves inside
a wrapped line instead of jumping to the next buffer line. When `'wrap'`
is off, this acts like |j|.

See also: |gk| |'wrap'| |motions|
