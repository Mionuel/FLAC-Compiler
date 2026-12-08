# Assignment 2 - Better diagnostics
## Diagnostic


## Parser



## Typechecker
The solution of the Typechecker was avoiding that the typechecker stopped checking the errors after the first wrong case. For example replacing the checks in loops that when an error was found it just returned the first one without checking the others, like in the function `typecheck_block`.
Another case was when a return statement just returned an error avoiding the following checks like in the function `typecheck_record`.
Instead of returning errors we used the previusly added type `Diagnostic` to add a field `pub diagnostics: Diagnostics`. So instead of doing `return ...` we used `self.diagnostics.push(...)` so that errors were accumulated instead of just return the first one.

## Print
For the rustc-style rendering we firstly added the crate `colored::Colorize` to add colors.
After that we removed the `_` in the filed `source` of source_map because we need it so that in the new method `get_line` to get the actual source code to point with the caracter `^`.
After that we put the line of the error and after the | the error. Because the lines needs to be aligned we used the format parameter `:>3` to set a minimum width of 3 caracter and align it to the right. To get the carets to the actual point we use `col` to add a number of spaces equal to the column the error is and we add the `^` and after that the message.