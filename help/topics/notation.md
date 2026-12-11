# Notation: how to read the help

## Commands

    ["x]       a register name, optional: `"ay` yanks into register a
    [count]    a number, optional: `3w` is three words
    {motion}   a motion or a text object: `w`, `$`, `iw` (|motions|)
    {char}     one char that you type
    {pattern}  a search pattern (|search|)
    [range]    a line range for an ex command (|ranges|)

## Keys

Keys use Vim notation:

    <C-w>      Ctrl and w             <A-o>      Alt (Option) and o
    <CR>       Enter                   <Esc>      Escape
    <BS>       Backspace               <Del>      Delete
    <Tab>      Tab                     <Space>    the space bar
    <lt>       the < key               <bar>      the vertical line key

`<C-w>s` is two keys: Ctrl-w, then s.

## Tags

A tag names a help page. A key of normal mode is its own tag: `dd`,
`<C-w>s`. Keys of other modes have a prefix:

    v_         visual mode: `v_S`
    i_         insert mode: `i_<C-r>`
    o_         after an operator: `o_iw`

Ex commands start with `:` (`:bdelete`), options are in quotes
(`'tabstop'`), and topics are plain words (`motions`). `:help` also finds a
tag without the prefix, so `:help bd` and `:help iw` work.

## Motions

A motion is **exclusive** if the operator stops before its end char (`dw`),
**inclusive** if it takes the end char (`de`), and **linewise** if it takes
whole lines (`dj`).
