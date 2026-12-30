/* expect-out: 5050\n */
/* expect-exit: 0 */
    .bss
buf:    .skip 32

    .text
    .globl _start
_start:
    mov x0, #0
    mov x1, #1
sum:
    add x0, x0, x1
    add x1, x1, #1
    cmp x1, #100
    b.le sum

    ldr x1, =buf
    add x1, x1, #32
    mov x5, x1
    mov w3, #10
    strb w3, [x1, #-1]!
    mov x4, #10
digit:
    udiv x2, x0, x4
    msub x3, x2, x4, x0
    add x3, x3, #'0'
    strb w3, [x1, #-1]!
    mov x0, x2
    cbnz x0, digit

    sub x2, x5, x1
    mov x8, #64
    mov x0, #1
    svc #0

    mov x8, #93
    mov x0, #0
    svc #0
