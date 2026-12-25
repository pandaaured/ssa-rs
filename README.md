# SSA-RS
`ssa-rs` is a hand-written Rust representation of a static single-assignment intermediate
representation. Currently, it has an LLVM IR lexer and parser such that we can extract
native data structure representations of LLVM IR. This project is intended to provide
infrastructure for conversion to a stable, production intermediate representation for any
potential future projects.

# USAGE
This project requires an installation of Rust.

We implement both an LLVM IR lexer (`ssa_rs::lex`) and a single-pass recursive-descent
parser (`ssa_rs::parse`) into our SSA IR (`ssa_rs::ssa`). The CLI (`cargo run -- <file_path>`)
currently runs the lexer and prints the resulting token stream; run `cargo test` to execute both
lexer and parser test suites.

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
### Functions
Currently, we implement a very restricted subset of the standard notion of a function in LLVM IR.
This looks something like
```ll
; ====--- FUNCTIONS ---====
define <ResultType> @<FunctionName> ([argument list]) { ... }
; the argument list is comma separated, arguments each have the following form:
<type> [name]

declare <ResultType> @<FunctionName> ([argument list])
```
Please see the unimplemented section for the features in a function definition that we have not yet
implemented.

### Types
```ll
; ====--- VOID TYPE ---====
void

; ====--- FIRST CLASS TYPES ---====
; ------- SINGLE VALUE TYPES -------
; https://llvm.org/docs/LangRef.html#integer-type
iN ; integer types (1 <= N <= 8388607)

; https://llvm.org/docs/LangRef.html#pointer-type
ptr ; opaque pointer 
```

### Instructions
This contains the list of currently accepted instructions in LLVM IR in the order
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


; ====--- BITWISE BINARY OPERATIONS ---====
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

; https://llvm.org/docs/LangRef.html#xor-instruction
<result> = xor <ty> <op1>, <op2>   ; yields ty:result


; ====--- MEMORY ACCESS AND ADDRESSING OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#load-instruction
<result> = load [volatile] <ty>, ptr <pointer>[, align <alignment>]

; https://llvm.org/docs/LangRef.html#store-instruction
store [volatile] <ty> <value>, ptr <pointer>[, align <alignment>] ; yields void


; ====--- OTHER OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#icmp-instruction
<result> = icmp <cond> <ty> <op1>, <op2>   ; yields i1
<result> = icmp samesign <cond> <ty> <op1>, <op2>   ; yields i1

; https://llvm.org/docs/LangRef.html#phi-instruction
<result> = phi <ty> [ <val0>, <label0> ], ... ; labeled blocks only

; https://llvm.org/docs/LangRef.html#call-instruction
[<result> =] call <ty> @<fn>(<function args>) ; direct calls only (includes @llvm.* intrinsics)
```

## Unimplemented sections of LLVM IR
### Linkage Types
Global variables and functions have one type of linkage out of all in the following list:
```ll
private
internal
available_externally
linkonce
weak
common
appending
extern_weak
linkonce_odr, weak_odr
external
```

### Calling Conventions
Functions, calls, and invokes have optional calling conventions associated with them.
We enforce an invariant that the calling convention associated with a caller and callee
must match, otherwise we have undefined behavior.
```ll
ccc ; This is the default if no other is specified.
fastcc
coldcc
ghccc
cc 11
anyregcc
preserve_mostcc
preserve_allcc
preserve_nonecc
cxx_fast_tlscc
tailcc
swiftcc
swifttailcc
cfguard_checkcc
cc <n>
```


### Functions
This is what the standard definition of a function looks like in LLVM IR.
```ll
; ====--- FUNCTIONS ---====
define [linkage] [PreemptionSpecifier] [visibility] [DLLStorageClass]
       [cconv] [ret attrs]
       <ResultType> @<FunctionName> ([argument list])
       [(unnamed_addr|local_unnamed_addr)] [AddrSpace] [fn Attrs]
       [section "name"] [partition "name"] [comdat [($name)]] [align N]
       [prefalign(N)] [gc] [prefix Constant] [prologue Constant]
       [personality Constant] (!name !N)* { ... }
; the argument list is comma separated, arguments each have the following form:
<type> [parameter Attrs] [name]

declare [linkage] [visibility] [DLLStorageClass]
        [cconv] [ret attrs]
        <ResultType> @<FunctionName> ([argument list])
        [(unnamed_addr|local_unnamed_addr)] [align N] [gc]
        [prefix Constant] [prologue Constant]
```

### Types
We list the remaining unimplemented types for LLVM IR.
```ll
; ====--- FUNCTION TYPE ---====
<returntype> (<parameter list>)
; the parameter list is a comma separated list of type specifiers.


; ====--- OPAQUE STRUCTURE TYPES ---====
%X = type opaque
%52 = type opaque

@g = external global %X


; ====--- FIRST CLASS TYPES ---====
; ------- SINGLE VALUE TYPES -------
; https://llvm.org/docs/LangRef.html#byte-type
bN ; byte types

; https://llvm.org/docs/LangRef.html#floating-point-types
half ; 16 bit floating-point
bfloat
float
double
fp128
x86_fp80
ppc_fp128

; https://llvm.org/docs/LangRef.html#x86-amx-type
x86_amx

; https://llvm.org/docs/LangRef.html#pointer-type
ptr addrspace(<n>) ; plain `ptr` (addrspace 0) is implemented

; https://llvm.org/docs/LangRef.html#target-extension-type
target("label")
target("label", void)
target("label", void, i32)
target("label", 0, 1, 2)
target("label", void, i32, 0, 1, 2)

; https://llvm.org/docs/LangRef.html#vector-type
< <# elements> x <elementtype> >          ; Fixed-length vector
< vscale x <# elements> x <elementtype> > ; Scalable vector


; ------- LABEL TYPE -------
; https://llvm.org/docs/LangRef.html#label-type
label


; ------- TOKEN TYPE -------
; https://llvm.org/docs/LangRef.html#label-type
token


; ------- METADATA TYPE -------
; https://llvm.org/docs/LangRef.html#metadata-type
metadata


; ------- AGGREGATE TYPES -------
; https://llvm.org/docs/LangRef.html#array-type
[<# elements> x <elementtype>]

; https://llvm.org/docs/LangRef.html#structure-type
%T1 = type { <type list> }     ; Identified normal struct type
%T2 = type <{ <type list> }>   ; Identified packed struct type
```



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



; ====--- BYTE OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#bitextract-instruction
<result> = bitextract <ty>, <bty> <source>, <ity> <offset>

; https://llvm.org/docs/LangRef.html#bitinsert-instruction
<result> = bitinsert <bty> <base>, <ty> <val>, <ity> <offset>


; ====--- VECTOR OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#extractelement-instruction
<result> = extractelement <n x <ty>> <val>, <ty2> <idx>  ; yields <ty>
<result> = extractelement <vscale x n x <ty>> <val>, <ty2> <idx> ; yields <ty>

; https://llvm.org/docs/LangRef.html#insertelement-instruction
<result> = insertelement <n x <ty>> <val>, <ty> <elt>, <ty2> <idx>
    ; yields <n x <ty>>
<result> = insertelement <vscale x n x <ty>> <val>, <ty> <elt>, <ty2> <idx>
    ; yields <vscale x n x <ty>>

; https://llvm.org/docs/LangRef.html#shufflevector-instruction
<result> = shufflevector <n x <ty>> <v1>, <n x <ty>> <v2>, <m x i32> <mask>
    ; yields <m x <ty>>
<result> = shufflevector <vscale x n x <ty>> <v1>, <vscale x n x <ty>> v2, <vscale x m x i32> <mask>
    ; yields <vscale x m x <ty>>


; ====--- AGGREGATE OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#extractvalue-instruction
<result> = extractvalue <aggregate type> <val>, <idx>{, <idx>}*

; https://llvm.org/docs/LangRef.html#insertvalue-instruction
<result> = insertvalue <aggregate type> <val>, <ty> <elt>, <idx>{, <idx>}*
    ; yields <aggregate type>


; ====--- MEMORY ACCESS AND ADDRESSING OPERATIONS ----===
; https://llvm.org/docs/LangRef.html#alloca-instruction
<result> = alloca [inalloca] <type> [, <ty> <NumElements>] [, align <alignment>] [, addrspace(<num>)]
    ; yields type addrspace(num)*:result

; https://llvm.org/docs/LangRef.html#load-instruction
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

; https://llvm.org/docs/LangRef.html#store-instruction
store [volatile] <ty> <value>, ptr <pointer>[, align <alignment>] [, !nontemporal !<nontemp_node>]
    [, !invariant.group !<empty_node>]                          ; yields void
store atomic [volatile] [elementwise] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")]
        <ordering>, align <alignment> [, !invariant.group !<empty_node>]
                                                                ; yields void
!<nontemp_node> = !{ i32 1 }
!<empty_node> = !{}

; https://llvm.org/docs/LangRef.html#fence-instruction
fence [syncscope("<target-scope>")] <ordering>  ; yields void

; https://llvm.org/docs/LangRef.html#cmpxchg-instruction
cmpxchg [weak] [volatile] ptr <pointer>, <ty> <cmp>, <ty> <new> [syncscope("<target-scope>")]
        <success ordering> <failure ordering>[, align <alignment>] ; yields  { ty, i1 }

; https://llvm.org/docs/LangRef.html#atomicrmw-instruction
atomicrmw [volatile] [elementwise] <operation> ptr <pointer>, <ty> <value> [syncscope("<target-scope>")] <ordering>[, align <alignment>]  ; yields ty

; https://llvm.org/docs/LangRef.html#getelementptr-instruction
<result> = getelementptr <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr inbounds <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr nusw <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr nuw <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr inrange(S,E) <ty>, ptr <ptrval>{, <ty> <idx>}*
<result> = getelementptr <ty>, <N x ptr> <ptrval>, <vector index type> <idx>


; ====--- CONVERSION OPERATIONS ---====
; https://llvm.org/docs/LangRef.html#trunc-to-instruction
<result> = trunc <ty> <value> to <ty2>             ; yields ty2
<result> = trunc nsw <ty> <value> to <ty2>         ; yields ty2
<result> = trunc nuw <ty> <value> to <ty2>         ; yields ty2
<result> = trunc nuw nsw <ty> <value> to <ty2>     ; yields ty2

; https://llvm.org/docs/LangRef.html#zext-to-instruction
<result> = zext <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#sext-to-instruction
<result> = sext <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#fptrunc-to-instruction
<result> = fptrunc [fast-math flags]* <ty> <value> to <ty2> ; yields ty2

; https://llvm.org/docs/LangRef.html#fpext-to-instruction
<result> = fpext [fast-math flags]* <ty> <value> to <ty2> ; yields ty2

; https://llvm.org/docs/LangRef.html#fptoui-to-instruction
<result> = fptoui <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#fptosi-to-instruction
<result> = fptosi <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#uitofp-to-instruction
<result> = uitofp [fast-math flags]* [nneg] <ty> <value> to <ty2> ; yields ty2

; https://llvm.org/docs/LangRef.html#sitofp-to-instruction
<result> = sitofp [fast-math flags]* <ty> <value> to <ty2> ; yields ty2

; https://llvm.org/docs/LangRef.html#ptrtoint-to-instruction
<result> = ptrtoint <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#ptrtoaddr-to-instruction
<result> = ptrtoaddr <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#inttoptr-to-instruction
<result> = inttoptr <ty> <value> to <ty2>[, !dereferenceable !<deref_bytes_node>]
            [, !dereferenceable_or_null !<deref_bytes_node>][, !nofreeobj !<empty_node>]            
    ; yields ty2

; https://llvm.org/docs/LangRef.html#bitcast-to-instruction
<result> = bitcast <ty> <value> to <ty2>             ; yields ty2

; https://llvm.org/docs/LangRef.html#addrspacecast-to-instruction
<result> = addrspacecast <pty> <ptrval> to <pty2>          ; yields pty2
<result> = addrspacecast nonnull <pty> <ptrval> to <pty2>  ; yields pty2


; ====--- OTHER INSTRUCTIONS ---====
; https://llvm.org/docs/LangRef.html#phi-instruction
<result> = phi [fast-math-flags] <ty> [ <val0>, <label0>], ...[, !nonnull !<empty_node>]
            [, !noundef !<empty_node>][, !range !<range-info>][, !nofpclass !<fpclass-info>]
            [, !align !<align_node>][, !dereferenceable !<deref_bytes_node>]
            [, !dereferenceable_or_null !<deref_bytes_node>]

; https://llvm.org/docs/LangRef.html#select-instruction
<result> = select [fast-math flags] selty <cond>, <ty> <val1>, <ty> <val2>             
    ; yields ty
    ; selty is either i1 or {<N x i1>}

; https://llvm.org/docs/LangRef.html#freeze-instruction
<result> = freeze ty <val>    ; yields ty:result

<result> = [tail | musttail | notail ] call [fast-math flags] [cconv] [ret attrs] [addrspace(<num>)]
           <ty>|<fnty> <fnptrval>(<function args>) [fn attrs] [ operand bundles ]

<resultval> = va_arg <va_list*> <arglist>, <argty

; https://llvm.org/docs/LangRef.html#landingpad-instruction
<resultval> = landingpad <resultty> <clause>+
<resultval> = landingpad <resultty> cleanup <clause>*

<clause> := catch <type> <value>
<clause> := filter <array constant type> <array constant>

; https://llvm.org/docs/LangRef.html#catchpad-instruction
<resultval> = catchpad within <catchswitch> [<args>*]

; https://llvm.org/docs/LangRef.html#cleanuppad-instruction
<resultval> = cleanuppad within <parent> [<args>*]
```

# REFERENCES
The syntax in the above sections was taken directly from the 
[LLVM Language Reference](https://llvm.org/docs/LangRef.html#llvm-language-reference-manual)
