// Exercise: write the function print, which writes the zero-terminated
// text whose address is in x0. Then the program prints two lines.
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"
written: .quad 0

    .text
    .globl _start
_start:
    ldr x0, =one
    bl print
    ldr x0, =two
    bl print
    mov x0, #0
    bl ExitProcess

// print(x0 = address of zero-terminated text)
print:
    stp x29, x30, [sp, #-32]!   // save the frame pointer and return address
    str x19, [sp, #16]          // and x19, which belongs to the caller
    mov x19, x0                 // the address, kept in x19 across the calls
    // TODO: GetStdHandle(-11); count the bytes at x19 (as in the loops
    //       lesson); WriteFile(handle, x19, count, written, 0)
    ldr x19, [sp, #16]
    ldp x29, x30, [sp], #32
    ret
