/* expect-out: Assembly!\n */
/* expect-exit: 0 */
    .data
msg:    .ascii "Assembly!\n"
    .equ len, . - msg
written: .quad 0

    .text
    .globl _start
_start:
    mov x0, #-11
    bl GetStdHandle
    ldr x1, =msg
    mov x2, #len
    ldr x3, =written
    mov x4, #0
    bl WriteFile

    mov x0, #0
    bl ExitProcess
