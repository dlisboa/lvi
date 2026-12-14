; Text objects for Rust. Written for vibi; the capture names follow
; nvim-treesitter-textobjects.
(function_item body: (block) @function.inner) @function.outer
(closure_expression body: (_) @function.inner) @function.outer
(struct_item body: (_) @class.inner) @class.outer
(enum_item body: (_) @class.inner) @class.outer
(impl_item body: (_) @class.inner) @class.outer
(trait_item body: (_) @class.inner) @class.outer
(parameters (parameter) @parameter.inner)
(parameters (self_parameter) @parameter.inner)
(arguments (_) @parameter.inner)
(type_arguments (_) @parameter.inner)
(line_comment) @comment.outer
(block_comment) @comment.outer
