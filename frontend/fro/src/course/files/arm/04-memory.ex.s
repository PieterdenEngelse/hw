// Exercise: swap the values of x and y in memory, then exit with
// x * 10 + y. After the swap that is 95.
    .data
x:  .quad 5
y:  .quad 9

    .text
    .globl _start
_start:
    ldr x4, =x
    ldr x5, =y
    // TODO: load both values, store each into the other's place

    ldr x0, [x4]
    mov x6, #10
    mul x0, x0, x6
    ldr x1, [x5]
    add x0, x0, x1
    mov x8, #93
    svc #0
