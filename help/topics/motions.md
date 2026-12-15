# Motions

A motion moves the cursor. After an operator, it gives the text that the
operator acts on (|operators|). Most take a [count].

## Left, right, up, down

|h| |l| |j| |k|     the arrow keys work too
|0| |^| |$| |g_|    the start, first non-blank, end, last non-blank
|<bar>|             a column

## Words

|w| |b| |e| |ge|    words; `W` `B` `E` `gE` for WORDs (|word|)

## Lines and the file

|gg| |G|            the first and the last line, or line [count]
|%|                 the matching bracket, or [count] percent of the file
|H| |M| |L|         the top, middle, bottom of the window
|}| |{|             paragraphs
|)| |(|             sentences

## In the line

|f| |F| |t| |T|     find a char; |;| and |,| repeat

## Syntax

|]f| |[f| |]c| |[c| the next or previous function, class or type

## Marks and searches

|'| |`|             go to a mark (|marks|)
|/| |?| |n| |N|     search (|search|)

Jumps (`G`, `gg`, `%`, `/`, `n`, `'a`, `H`, `gd`, and changes of buffer)
go into the jump list; |<C-o>| goes back (|marks|).
