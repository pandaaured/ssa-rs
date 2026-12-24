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

## Implemented sections of LLVM IR

### Instructions
This contains the list of currently accepted instructions in LLVM IR in the orde
in which they occur in the LLVM Language Reference.
```ll
; ====--- TERMINATOR INSTRUCTIONS ---====
; https://llvm.org/docs/LangRef.html#ret-instruction
ret <type> <value> ; Return a value from a non-void function.
ret void           ; Return from void function.

; https://llvm.org/docs/LangRef.html#br-instruction
br i1 <cond>, label <iftrue>, label <iffalse>
br label <dest>    ; Unconditional branch.


; ====--- BINARY INSTRUCTIONS ---====
; https://llvm.org/docs/LangRef.html#add-instruction
<result> = add <ty> <op1>, <op2>         ; yields ty:result
<result> = add nuw <ty> <op1>, <op2>     ; yields ty:result
<result> = add nsw <ty> <op1>, <op2>     ; yields ty:result
<result> = add nuw nsw <ty> <op1>, <op2> ; yields ty:result

; https://llvm.org/docs/LangRef.html#sub-instruction
<result> = sub <ty> <op1>, <op2>         ; yields ty:result
<result> = sub nuw <ty> <op1>, <op2>     ; yields ty:result
<result> = sub nsw <ty> <op1>, <op2>     ; yields ty:result
<result> = sub nuw nsw <ty> <op1>, <op2> ; yields ty:result

; https://llvm.org/docs/LangRef.html#mul-instruction
<result> = mul <ty> <op1>, <op2>         ; yields ty:result
<result> = mul nuw <ty> <op1>, <op2>     ; yields ty:result
<result> = mul nsw <ty> <op1>, <op2>     ; yields ty:result
<result> = mul nuw nsw <ty> <op1>, <op2> ; yields ty:result

; https://llvm.org/docs/LangRef.html#udiv-instruction
<result> = udiv <ty> <op1>, <op2>         ; yields ty:result
<result> = udiv exact <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#sdiv-instruction
<result> = sdiv <ty> <op1>, <op2>         ; yields ty:result
<result> = sdiv exact <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#urem-instruction
<result> = urem <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#srem-instruction
<result> = srem <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#shl-instruction
<result> = shl <ty> <op1>, <op2>           ; yields ty:result
<result> = shl nuw <ty> <op1>, <op2>       ; yields ty:result
<result> = shl nsw <ty> <op1>, <op2>       ; yields ty:result
<result> = shl nuw nsw <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#lshr-instruction
<result> = lshr <ty> <op1>, <op2>         ; yields ty:result
<result> = lshr exact <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#ashr-instruction
<result> = ashr <ty> <op1>, <op2>         ; yields ty:result
<result> = ashr exact <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#and-instruction
<result> = and <ty> <op1>, <op2>   ; yields ty:result

; https://llvm.org/docs/LangRef.html#or-instruction
<result> = or <ty> <op1>, <op2>   ; yields ty:result
<result> = or disjoint <ty> <op1>, <op2>   ; yields ty:result

; ====--- OTHER OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#icmp-instruction
<result> = icmp <cond> <ty> <op1>, <op2>   ; yields i1 or <N x i1>:result
<result> = icmp samesign <cond> <ty> <op1>, <op2>   ; yields i1 or <N x i1>:result
```

## Unimplemented sections of LLVM IR

### Instructions
The following instructions have yet to be implemented in LLVM IR. Again presented
in the order in which they occur in the LLVM Language Reference.
```ll
; ====--- TERMINATOR INSTRUCTIONS ---====
; https://llvm.org/docs/LangRef.html/#switch-instruction
switch <intty> <value>, label <defaultdest> [ <intty> <val>, label <dest> ... ]

; https://llvm.org/docs/LangRef.html/#indirectbr-instruction
indirectbr ptr <address>, [ label <dest1>, label <dest2>, ... ]

; https://llvm.org/docs/LangRef.html#invoke-instruction
<result> = invoke [cconv] [ret attrs] [addrspace(<num>)] <ty>|<fnty>
           <fnptrval>(<function args>) [fn attrs] [operand bundles]
           to label <normal label> unwind label <exception label>

; https://llvm.org/docs/LangRef.html#callbr-instruction
<result> = callbr [cconv] [ret attrs] [addrspace(<num>)] <ty>|<fnty>
           <fnptrval>(<function args>) [fn attrs] [operand bundles]
           to label <fallthrough label> [indirect labels]

; https://llvm.org/docs/LangRef.html#resume-instruction
resume <type> <value>

; https://llvm.org/docs/LangRef.html#catchswitch-instruction
<resultval> = catchswitch within <parent>
              [ label <handler1>, label <handler2>, ... ] unwind to caller
<resultval> = catchswitch within <parent>
              [ label <handler1>, label <handler2>, ... ] unwind label <default>

; https://llvm.org/docs/LangRef.html#catchret-instruction
catchret from <token> to label <normal>

; https://llvm.org/docs/LangRef.html#cleanupret-instruction
cleanupret from <value> unwind label <continue>
cleanupret from <value> unwind to caller

; https://llvm.org/docs/LangRef.html#unreachable-instruction
unreachable


; ====--- UNARY OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#fneg-instruction
<result> = fneg [fast-math flags]* <ty> <op1>    ; yields ty:result


; ====--- BINARY OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#fadd-instruction
<result> = fadd [fast-math flags]* <ty> <op1>, <op2> ; yields ty:result

; https://llvm.org/docs/LangRef.html#fsub-instruction
<result> = fsub [fast-math flags]* <ty> <op1>, <op2> ; yields ty:result

<result> = fmul [fast-math flags]* <ty> <op1>, <op2>   ; yields ty:result

<result> = fdiv [fast-math flags]* <ty> <op1>, <op2>   ; yields ty:result

<result> = frem [fast-math flags]* <ty> <op1>, <op2>   ; yields ty:result


; ====--- BITWISE BINARY OPERATIONS ---====
<result> = xor <ty> <op1>, <op2>   ; yields ty:result


; ====--- BYTE OPERATIONS ---====
<result> = bitextract <ty>, <bty> <source>, <ity> <offset>

<result> = bitinsert <bty> <base>, <ty> <val>, <ity> <offset>


; ====--- VECTOR OPERATIONS ---====
<result> = extractelement <n x <ty>> <val>, <ty2> <idx>  ; yields <ty>
<result> = extractelement <vscale x n x <ty>> <val>, <ty2> <idx> ; yields <ty>

<result> = insertelement <n x <ty>> <val>, <ty> <elt>, <ty2> <idx>
    ; yields <n x <ty>>
<result> = insertelement <vscale x n x <ty>> <val>, <ty> <elt>, <ty2> <idx>
    ; yields <vscale x n x <ty>>

<result> = shufflevector <n x <ty>> <v1>, <n x <ty>> <v2>, <m x i32> <mask>
    ; yields <m x <ty>>
<result> = shufflevector <vscale x n x <ty>> <v1>, <vscale x n x <ty>> v2, <vscale x m x i32> <mask>
    ; yields <vscale x m x <ty>>


; ====--- AGGREGATE OPERATIONS ---====
<result> = extractvalue <aggregate type> <val>, <idx>{, <idx>}*

<result> = insertvalue <aggregate type> <val>, <ty> <elt>, <idx>{, <idx>}*
    ; yields <aggregate type>


; ====--- MEMORY ACCESS AND ADDRESSING OPERATIONS ----===
<result> = alloca [inalloca] <type> [, <ty> <NumElements>] [, align <alignment>] [, addrspace(<num>)]
    ; yields type addrspace(num)*:result

<result> = load [volatile] <ty>, ptr <pointer>[, align <alignment>][, !nontemporal !<nontemp_node>]
                    [, !invariant.load !<empty_node>][, !invariant.group !<empty_node>]
                    [, !nonnull !<empty_node>][, !dereferenceable !<deref_bytes_node>]
                    [, !dereferenceable_or_null !<deref_bytes_node>]
                    [, !align !<align_node>][, !noundef !<empty_node>]
<result> = load atomic [volatile] [elementwise] <ty>, ptr <pointer> [syncscope("<target-scope>")]
                    <ordering>, align <alignment> [, !invariant.group !<empty_node>]
!<nontemp_node> = !{ i32 1 }
!<empty_node> = !{}
!<deref_bytes_node> = !{ i64 <dereferenceable_bytes> }
!<align_node> = !{ i64 <value_alignment> }


store [volatile] <ty> <value>, ptr <pointer>[, align <alignment>] [, !nontemporal !<nontemp_node>]
    [, !invariant.group !<empty_node>]                          ; yields void
store atomic [volatile] [elementwise] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")]
        <ordering>, align <alignment> [, !invariant.group !<empty_node>]
                                                                ; yields void
!<nontemp_node> = !{ i32 1 }
!<empty_node> = !{}

fence [syncscope("<target-scope>")] <ordering>  ; yields void

cmpxchg [weak] [volatile] ptr <pointer>, <ty> <cmp>, <ty> <new> [syncscope("<target-scope>")] <success ordering> <failure ordering>[, align <alignment>] ; yields  { ty, i1 }

atomicrmw [volatile] [elementwise] <operation> ptr <pointer>, <ty> <value> [syncscope("<target-scope>")] <ordering>[, align <alignment>]  ; yields ty

<result> = getelementptr <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr inbounds <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr nusw <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr nuw <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr inrange(S,E) <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr <ty>, <N x ptr> <ptrval>, <vector index type> <idx>

```
TODO: Fill out all sections after this one.
