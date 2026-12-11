# J: join lines

`[count]J`

Join [count] lines (at least two) into one. Each line break and the indent
of the next line become one space. There is no space if the next line is
empty or starts with `)`, or if the line ends with a space.

With several cursors, each cursor joins its lines, as one undo step.

See also: |gJ| |:join| |v_J|
