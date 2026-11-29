# For
For was the first to be solved. First we added the new token for `for` in [token.rs](rwetac/src/token.rs). 
Then we also tried to edit the [ast.rs](rwetac/src/ast.rs) to add a new kind of statement but we soon realized that 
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
After solving the for it was the turn of the do-while. First we added the new token for the do while loop: `do` in [token.rs](rwetac/src/token.rs).

After added the token we modified the [parser.rs](rwetac/src/parser.rs) to recognize the token and parse it in the newly created function `parse_dowhile` using as said above the implementation of `parse_while` Aas a reference.

We found two solutions:
    - the first was to make a two layered statement that used the body inside the while in two places: an "inner shell" that was the while statement that had the guard (condition of the while) and the body, the second was a statement with the first while-statement and again the body, so that the body was executed first and then we entered the while.
    The problem with this solution was that we had borrowing error's so we needed to implement clone in the Statement and all his components
    - the second was to make a condition with an or expression of the guard and a controller variable that the first time was set to true and after be set at false, making it loop for the first time without checking the guard.

We decided to implement the second solution to avoid changing too much of the compiler.
The code examples are available in [my_demos](my_demos) directory.