declare void @initialize()               ; empty param
declare i8 @read_byte(i1, i16, i32, i64) ; unnamed param
declare i64 @0(i32 %count, i64 %offset)  ; named param

; ret statement with void type
define void @noop() {
  ret void
}

; ret statement with nonvoid type
define i16 @identity(i16 %0) {
  %res = add i16 %0, 0
  ret i16 %res
}
