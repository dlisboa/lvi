; Text objects for Python. Written for vibi.
(function_definition body: (block) @function.inner) @function.outer
(class_definition body: (block) @class.inner) @class.outer
(parameters (_) @parameter.inner)
(argument_list (_) @parameter.inner)
(comment) @comment.outer
