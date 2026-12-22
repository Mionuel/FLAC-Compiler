# Files changed
- [available_expr.rs](rwetac/src/opt/available_expr.rs) where the new available expressions analysis
- [cse.rs](rwetac/src/opt/available_expr.rs) where is done the CSE
- [facts.rs](rwetac/src/opt/facts.rs) to include the new analysis type
- [settings.rs](rwetac/src/setting.rs) to add the new available-expressions CLI flag and the CSE in the optimizations pass
- [wtac_ast.rs](rwetac/src/wtac/wtac_ast.rs) to derive some traits on Uops and Bops
- [optimizer.rs](rwetac/src/opt/optimizer.rs) to add the CSE to the pipeline

# Available Expressions Analysis
The first step was to look at the other examples to understand how the `Analysis` trait worked and how different types of analyses did their job. The most useful one was by far the [copies.rs](rwetac/src/opt/copies.rs) since it is also a must forward analysis, just like available expressions. Then we decide to create our own struct for `Expressions` that would be constructed from instructions using the `Expressions::from_instr` associated method. We also used the helper `normalize_srcs` that standardizes the order of operands of an expression, so `a + b` and `b + a` are recognized as the same expressions, whenever the operator is commutative.

To implement the `Analysis` trait looked at [copies.rs](rwetac/src/opt/copies.rs) and copied over all the implementations that were the same in our case (namely the `direction`, `initial_fact` and `combine` methods). At this point the `Fact` type was defined as `Fact<Expression>` since we still haven't thought about CSE pass. Then `init_facts` needed to be implemented, which also required the `all_exprs` helper that extracts expressions from a CFG node, also inspired by [copies.rs](rwetac/src/opt/copies.rs).
For the flow method the first addition was to GEN new facts whenever an expression was encountered, then came the first KILL that via the `liveness::def_of_instr` looks up an operand of an expression to check if it has been modified. Always following the [copies.rs](rwetac/src/opt/copies.rs) we also added the globals set to our `Analysis` type to implement the KILL on function calls so that the operands that were also globals wouldn't get modified as side effect. 

Some additional helpers like `uses_var` and `in_globals` were extracted to tidy up the code a bit.

At this point the facts were functional, so we decided to look at the CSE, but we soon came to the conclusion that we also needed to track the holders of expressions, so the `Fact` associated type was changed to `Fact<(Expression, String)>`. The most notable consequence of this change was the GEN step needed to be moved after the KILLS so that a KILL would immediately undo a GEN. This also required to add a guard to GEN that prevents adding expressions that had their holder as an operand, thus preventing instructions like `x = x + 1` from being added as a fact.

The first 3 demos showcase that the facts are correctly eliminated in the case of Uops, Bops and function calls with globals.

# Common Subexpressions Elimination
To implement the CSE we first added it to the pipeline so that every time our compiler does the optimization it will also check our work. So we created the file [cse.rs](rwetac/src/opt/cse.rs) to separate the analysis from the cse.

In the [optimizer.rs](rwetac/src/opt/optimizer.rs) we made the same approach as the one in Copy Propagation, we ran the `Available Expressions Analysis`, collected the results from the solver and passed them to the CSE.

In the CSE we check the pair whose `Expression` matches the `Expression::from_instr(instr)` and if is found we replace the redundant arithmetic or unary operation with a `Copy` of the value stored in the holder variable. Then we added the vector replacements to collect the eliminations we did so that we could print them in the terminal to make it easier to display.

The last 2 demos showcase that the subexpressions are correctly eliminated and the computing dropped if a value is changed.