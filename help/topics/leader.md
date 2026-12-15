# The <Space> leader

`<Space>` starts a group of keys in normal and visual mode. After an
operator, `<Space>` is still the motion `l`.

|<Space>w|   the window keys (`<Space>wv` is `<C-w>v`)
|<Space>y|   yank to the clipboard
|<Space>p|   paste from the clipboard
|<Space>/|   live grep: search the project (|:grep|)
|<Space>r|   rename (|lsp|)
|<Space>a|   code actions (|lsp|)
|<Space>k|   hover (|lsp|)
|<Space>f|   find files (|:find-file|)
|<Space>b|   buffer picker (|:buffer-picker|)
|<Space>s|   document symbols (|:symbols|)
|<Space>S|   workspace symbols
|<Space>d|   diagnostics picker
|<Space>g|   the same as <Space>/
|<Space>j|   jumplist picker
|<Space>o|   recent files (|:recent|)
|<Space>u|   undo tree picker (|:undo|)
|<Space>:|   ex-command picker

Wait after `<Space>` and the which-key popup lists the keys (|which-key|).
