/* expect-exit: 95 */
    .data
x:  .quad 5
y:  .quad 9

    .text
    .globl _start
_start:
    ldr x4, =x
    ldr x5, =y
    ldr x1, [x4]
    ldr x2, [x5]
    str x2, [x4]
    str x1, [x5]

    ldr x0, [x4]
    mov x6, #10
    mul x0, x0, x6
    ldr x1, [x5]
    add x0, x0, x1
    mov x8, #93
    svc #0
