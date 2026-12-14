; Text objects for JavaScript, TypeScript and TSX. Written for vibi.
(function_declaration body: (statement_block) @function.inner) @function.outer
(function_expression body: (statement_block) @function.inner) @function.outer
(method_definition body: (statement_block) @function.inner) @function.outer
(arrow_function body: (_) @function.inner) @function.outer
(class_declaration body: (class_body) @class.inner) @class.outer
(formal_parameters (_) @parameter.inner)
(arguments (_) @parameter.inner)
(comment) @comment.outer
