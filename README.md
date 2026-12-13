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

TODO: Make a command line interface that is more consistent and functional!

# DEVELOPER REFERENCE
This project is continually changing and expanding the scope of programs that it is capable of
running. As such, there should be a more definite workflow for adding functionality to the
program.

## Adding Instructions
First, add the instruction in `instructions.rs` as an enum variant `InstructionName(InstructionName)`,
where the nested `InstructionName` is a struct that is either instantiated via macro, depending on the
pattern of optional keywords it takes, or is implemented by hand. Such a struct must also have an
`instruction_name` function which acts as a constructor for said instruction. Add a hyperlink to the
section of the LLVM Language Reference corresponding to this instruction.

Second, add the instruction to `lex.rs` as a variant of `TokenKind`. Then, add it to one of the various
lexing functions depending on what behavioral category it falls under.

## Adding Keywords
TODO.

## Adding Types
TODO.
