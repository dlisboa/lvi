# :vglobal: run a command on lines that do not match

`:[range]v/{pattern}/{command}`

As |:global|, for the lines that do not match {pattern}.

Example: `:v/\S/d` deletes the blank lines.
