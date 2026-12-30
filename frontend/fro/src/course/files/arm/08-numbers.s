/* expect-out: 1234\n */
/* expect-exit: 0 */
// Print the number 1234 in decimal: divide by 10 again and again; each
// remainder is the next digit from the right.
    .bss
buf:    .skip 32        // 32 bytes of zeroed space

    .text
    .globl _start
_start:
    mov x0, #1234       // the number to print
    ldr x1, =buf
    add x1, x1, #32     // start at the end of the buffer
    mov x5, x1          // remember the end
    mov w3, #10         // a newline last
    strb w3, [x1, #-1]!     // x1 = x1 - 1, then store the byte there
    mov x4, #10
digit:
    udiv x2, x0, x4     // x2 = x0 / 10
    msub x3, x2, x4, x0 // x3 = x0 - x2 * 10: the remainder
    add x3, x3, #'0'    // 0..9 -> the characters '0'..'9'
    strb w3, [x1, #-1]!
    mov x0, x2
    cbnz x0, digit      // anything left?

    sub x2, x5, x1      // length = end - first digit
    mov x8, #64
    mov x0, #1
    svc #0

    mov x8, #93
    mov x0, #0
    svc #0
