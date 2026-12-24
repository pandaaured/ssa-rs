; Lexing error (Invalid identifier, name with quotes "bad")
define void @f() {
  %"bad" = add i32 1, 2
  ret void
}


