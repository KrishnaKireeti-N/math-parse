A very simple math parser in rust (no external dependencies)

main.rs is like a demo for how to use the math_parser, `cargo r` to check it out.

You can customize the Solver for custom operations and the Tokenzier for operating on other types (like vectors, complex numbers) the parser wouldn't need changes .. well as long as some mathematical properties like associativity and some other small smack are similar

**Technical**
- LL(1) parsing to build the AST
- Solver API for custom functionality
- the exb/ (meaning expression builder) can be added to any project strucuture with the corresponding exb.rs for use (no external dependencies)
