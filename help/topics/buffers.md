# Buffers

A buffer is a file in memory. vibi keeps each opened file loaded until you
delete its buffer, so a window can show it again at once.

|:ls|          list the buffers
|:buffer|      show a buffer by number or name
|:bnext| |:bprevious|   the next or previous buffer
|:bdelete|     unload a buffer
|<C-^>| |:balt|   the alternate buffer (the one shown before)
|:edit|        open a file
|:args|        open several files; show the argument list
|:wall|        write all changed buffers
|:filepath|    show the absolute path of the file
