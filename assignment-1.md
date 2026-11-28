# For
For was the first to be solved. First we added the new token for `for` in [token.rs](rwetac/src/token.rs). 
Then we also tried to edit the [token.rs](rwetac/src/token.rs) to add a new kind of statement but we soon realized that 
it would require us to modify the whole compiler stack, so the file was left as is.

The next step was to modify [parser.rs](rwetac/src/parser.rs) to recognize the new token and parse it.
For that we added the function `parse_for` and we used the implementation of `parse_while` as a reference.
Our solution was to basically insert the iterator variable initialization before the while loop and the iterator operation (inc, dec, etc.) 
inside the while's body, in the very end. All these changes were bundled into the final compound statement that includes the iterator modification
and the modified while statement. This is the "sugar" part of the solution.

We also added the possibility to use both `the for(i: int = 0; i < 10; i = i + 1;)` and `for i: int = 0; i < 10; i = i + 1;` syntaxes 
by optionally consuming the parenthesis.

One particular thing about our implementation is that the third semicolon is required if the statement that modifies the iterator variable 
is not followed by a new line. This is a result of the `parse_statement` implementation, which requires a semicolon inside the `Var` case.

The code examples are available in [my_demos](my_demos) directory. The file [lexer.rs](rwetac/src/lexer.rs) was also modified to print every token it comes across for debug purposes.

# Do while