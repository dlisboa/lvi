; Text objects for C. Written for vibi.
(function_definition body: (compound_statement) @function.inner) @function.outer
(struct_specifier body: (field_declaration_list) @class.inner) @class.outer
(parameter_list (_) @parameter.inner)
(argument_list (_) @parameter.inner)
(comment) @comment.outer
