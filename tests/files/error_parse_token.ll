define i32 @f() {
  %x = add nuw nuw i32 1, 2 ; two nuws is bad nuws
  ret i32 %x
}
