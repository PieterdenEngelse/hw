// Exercise: the text below ends with a zero byte instead of a known length.
// Count its bytes with a loop (stop at the zero), then write it out with
// that count as the length.
    .data
text:   .asciz "loops are fun\n"    // .asciz adds the zero byte

    .text
    .globl _start
_start:
    ldr x1, =text
    mov x2, #0          // the count
    // TODO: loop: load the byte at [x1, x2] (ldrb w3, [x1, x2]),
    //       stop when it is 0 (cbz), otherwise add 1 to x2 and go again

    mov x8, #64
    mov x0, #1
    svc #0              // write(1, x1, x2)

    mov x8, #93
    mov x0, #0
    svc #0
