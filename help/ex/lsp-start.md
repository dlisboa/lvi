# :lsp-start: start the language server

`:lsp-start`

Start the language server of this buffer. Use it after |:lsp-stop|, or
after a server that failed to start. If a server is running already, a
message says so. If the buffer has no language server, or the program is
not on `PATH`, the command fails with a message (|:lsp-log| and
`vibi --health` tell more).

See also: |:lsp-restart| |:lsp-stop| |lsp|
