; Lexing error (Unknown keyword, xor)
define void @f() {
  %x = xor i32 1, 2
  ret void
}
