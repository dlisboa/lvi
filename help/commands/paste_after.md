# p: paste after

`["x][count]p`

Put the text of register `x` (or the unnamed register) after the cursor,
[count] times. Text of whole lines goes below the cursor line. The cursor
goes to the last char of charwise text, or to the first line of linewise
text.

With several cursors: if the register has one part per cursor (from a
yank with the same number of cursors), each cursor pastes its own part.
Else each cursor pastes the whole text.

See also: |P| |y| |registers| |<Space>p|
