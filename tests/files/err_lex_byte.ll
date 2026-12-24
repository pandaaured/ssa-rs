; Lexing error (Unexpected byte, +)
define void @f() { 
  %x = add i32 1 + 2 
  ret void 
}
