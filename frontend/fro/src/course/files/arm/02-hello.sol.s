/* expect-out: Assembly!\n */
/* expect-exit: 0 */
    .data
msg:    .ascii "Assembly!\n"
    .equ len, . - msg

    .text
    .globl _start
_start:
    mov x8, #64
    mov x0, #1
    ldr x1, =msg
    mov x2, #len
    svc #0

    mov x8, #93
    mov x0, #0
    svc #0
