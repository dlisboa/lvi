; Text objects for Go. Written for vibi.
(function_declaration body: (block) @function.inner) @function.outer
(method_declaration body: (block) @function.inner) @function.outer
(func_literal body: (block) @function.inner) @function.outer
(type_declaration) @class.outer
(parameter_list (_) @parameter.inner)
(argument_list (_) @parameter.inner)
(comment) @comment.outer
