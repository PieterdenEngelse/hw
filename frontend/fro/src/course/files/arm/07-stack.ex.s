// Exercise: write the function print, which writes the zero-terminated
// text whose address is in x0. Then the program prints two lines.
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"

    .text
    .globl _start
_start:
    ldr x0, =one
    bl print
    ldr x0, =two
    bl print

    mov x8, #93
    mov x0, #0
    svc #0

// print(x0 = address of zero-terminated text)
print:
    // TODO: count the bytes (as in the loops lesson), then
    //       write(1, address, count) - write wants the address in x1
    ret
