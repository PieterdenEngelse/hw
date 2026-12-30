// Exercise: the text below ends with a zero byte instead of a known length.
// Count its bytes with a loop (stop at the zero), then write it out with
// that count as the length.
    .data
text:   .asciz "loops are fun\n"    // .asciz adds the zero byte
written: .quad 0

    .text
    .globl _start
_start:
    mov x0, #-11
    bl GetStdHandle     // x0 = the handle; the loop leaves x0 alone
    ldr x1, =text
    mov x2, #0          // the count
    // TODO: loop: load the byte at [x1, x2] (ldrb w3, [x1, x2]),
    //       stop when it is 0 (cbz), otherwise add 1 to x2 and go again

    ldr x3, =written
    mov x4, #0
    bl WriteFile        // WriteFile(handle, x1, x2, written, 0)

    mov x0, #0
    bl ExitProcess
