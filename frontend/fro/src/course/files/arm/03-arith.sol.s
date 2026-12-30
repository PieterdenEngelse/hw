/* expect-exit: 44 */
    .text
    .globl _start
_start:
    mov x1, #7
    mov x2, #8
    mul x1, x1, x2
    mov x3, #100
    sub x3, x3, x1

    mov x0, x3
    mov x8, #93
    svc #0
