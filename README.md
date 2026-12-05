# SSA-RS
`ssa-rs` is a hand-written Rust representation of a static single-assignment intermediate
representation. Currently, it has an LLVM IR lexer and parser such that we can extract
native data structure representations of LLVM IR. This project is intended to provide
infrastructure for conversion to a stable, production intermediate representation for any
potential future projects.

# USAGE
This project requires an installation of Rust.

*Currently*, this project only acts as a lexer for small amounts of LLVM IR, but the infrastructure 
is in place for it to do much more than just lex LLVM IR. To run the project, simply input
`cargo run -- <file_path>`. The expected output should be a sequence of tokens if the input
was a legitimate LLVM IR file. (For future reference: only need to implement recursive parsing
functions for sub-components of modules and functions and will be able to have fully extracted an
SSA representation of an LLVM IR program).
