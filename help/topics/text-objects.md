# Text objects

A text object selects a region around the cursor. Use it after an
operator (`diw`, `ci(`) or in visual mode (`vi"`). `i` is "inner" (without
the delimiters or the blanks); `a` is "around" (with them).

|iw| |aw| |iW| |aW|   words and WORDs
|is| |as|             sentences
|ip| |ap|             paragraphs
|i(| |a(|             `( )` blocks; also `[ ]`, `{ }` and `< >`
|i"| |a"|             quoted text; also `'` and backticks
|it| |at|             tag blocks: `<b>...</b>`
|af| |if|             functions (syntax); also |ac| |aa| |a/| (|o_af|)

|<A-o>| grows the selection through these objects (|widen|).
