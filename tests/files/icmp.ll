define i1 @compare(i32 %a, i32 %b) {
  %r = icmp samesign slt i32 %a, %b
  ret i1 %r
}
