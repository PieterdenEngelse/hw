/* expect-exit: 25 */
// A function, called twice: square(3) + square(4).
    .text
    .globl _start
_start:
    mov x0, #3          // the argument goes in x0
    bl square           // branch with link: x30 = where to come back
    mov x19, x0         // keep the result in x19, which functions leave alone

    mov x0, #4
    bl square
    add x0, x0, x19

    mov x8, #93
    svc #0

// square(x0) -> x0
square:
    stp x29, x30, [sp, #-16]!   // save the frame pointer and return address
    mul x0, x0, x0
    ldp x29, x30, [sp], #16     // restore them
    ret                         // back to the address in x30
