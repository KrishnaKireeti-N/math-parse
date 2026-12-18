A very simple math parser in rust (no external dependencies)

`exb/examples/demo.rs` is a demo for how to use the library, `cargo r --example demo` to check it out.

**Technical**
- Pratt parsing to build the AST
- Solver API for custom functionality
- the exb/ (meaning expression builder) can be added to any project strucuture with the corresponding exb.rs for use (no external dependencies)
