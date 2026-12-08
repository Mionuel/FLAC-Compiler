# Assignment 2 - Better diagnostics
## Files changed
- `parser.rs` explained below
- `typechecker.rs` explained below
- `diagnostics.rs` for Diagnostic and Diagnostics types
- `compile.rs` for printing our diagnostics at different stages
- `wtac/wtac_gen/exprs.rs` to accommodate the new expression kind

## Diagnostic
A new file was introduced `diagnostics.rs`. It contains the `Diagnostic` type that represent a single error reported by the compiler. Also, a wrapper for the vector type called `Diagnostics` 
was also introduced to be able to modify the default behaviour of vector methods in a way that suited our implementation.

The most notable methods here are:
1. `print` - formatted rustc style printer for a single diagnostic
2. `push` - pushes a new diagnostic only if the last one does not have the exact same span (useful for preventing cascading errors)

Additional helper types like the `Suggestion` enum and the `Label` struct were introduced to better reflect the structure of the diagnostic.
In particular, the `Suggestion` was made an enum so that it can contain both a single note for the end user both also a helpful message that guides the user.

## Parser
The first step was to wire up diagnostics to the parser, this was done by creating a new field diagnostics of type `Diagnosticts` that is initialized on parser creation.

After that an new `ExpressionKind::Error` was added to replace the broken nodes of the AST for the later stages of the parser.

To make the parser be able to recover from errors, the parse return type was changed from `Result` to `(Program, Diagnostics)`, `parse_program`'s return type was changed in a simillar way.
Whenever these entry points encounter an error it gets pushed into the diagnostics field.

Instead of modifying every other method in the parser to be infallible we decided to identify a small subset of most impactful methods and changed them instead. 
This was a design decision made specifically to avoid a ground up rewrite of the parser. The idea is that whenever an error is encountered the usual Result methods bubble up the error
until it hits one of critical methods mentioned earlier. These methods include: `parse_expression`, `parse_statement`, `parse_block`, `parse_function`, `parse_record`.
The most important of these being `parse_expression` which is the only method that produces an `ExpressionKind::Error` node for the AST.

In order to make those functions infallible few important things were changed:
1. expect no longer blindly consumes the token it "expects" to see
2. recovery points had to be added so a single error would not cascade into a bunch of garbage errors
3. the immediate helper functions written specifically for these methods needed to be adjusted as well

Two main methods are responsible for synchronization (but also some on sight sync needed to be done as well):
1. `recov_until` - that consume tokens until a stop token has been reached
2. `expect_or_recov` - if a token it expects is not present, it starts consuming tokens until either the expected one is found or a stop token has been reached

The above is a brief description of the changes, since preventing cascading errors required quite some fiddling. A set of examples was provided that we considered to be the most 
descriptive (and the ones that worked (T-T) ).

## Typechecker
The solution of the Typechecker was avoiding that the typechecker stopped checking the errors after the first wrong case. For example replacing the checks in loops that when an error was found it just returned the first one without checking the others, like in the function `typecheck_block`.
Another case was when a return statement just returned an error avoiding the following checks like in the function `typecheck_record`.
Instead of returning errors we used the previusly added type `Diagnostic` to add a field `pub diagnostics: Diagnostics`. So instead of doing `return ...` we used `self.diagnostics.push(...)` so that errors were accumulated instead of just return the first one.

## Print
For the rustc-style rendering we firstly added the crate `colored::Colorize` to add colors.
After that we removed the `_` in the filed `source` of source_map because we need it so that in the new method `get_line` to get the actual source code to point with the caracter `^`.
After that we put the line of the error and after the | the error. Because the lines needs to be aligned we used the format parameter `:>3` to set a minimum width of 3 caracter and align it to the right. To get the carets to the actual point we use `col` to add a number of spaces equal to the column the error is and we add the `^` and after that the message.

## Issues
For time constraint reasons we did not manage to properly realize secondary spans.