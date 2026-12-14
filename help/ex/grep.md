# :grep: search the project

`:grep [text]`, `:Grep`, `:global-search`

Open the live grep picker with {text} as the first query. It searches
at once. Without {text} the query is empty. See |<Space>/| for the keys.
Each change of the query searches the project root again, 150 ms after
the last key (see |<Space>f|), and the list is not filtered by the
picker.

See also: |<Space>/| |:find-file|
