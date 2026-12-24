define void @binary_instructions(i32 %a, i32 %b) {
  %1 = add i32 %a, %b
  ; fadd
  %2 = sub i32 %a, %b
  ; fsub
  %3 = mul i32 %a, %b
  ; fmul
  %4 = udiv i32 %a, %b
  %5 = sdiv i32 %a, %b
  ; fdiv
  %6 = urem i32 %a, %b
  %7 = srem i32 %a, %b
  ; frem
  ret void
}

define void @bitwise_binary_op(i32 %a, i32 %b) {
  %1 = shl i32 %a, %b
  %2 = lshr i32 %a, %b
  %3 = ashr i32 %a, %b
  %4 = and i32 %a, %b
  %5 = or  i32 %a, %b
  %6 = xor i32 %a, %b
  ret void
}
