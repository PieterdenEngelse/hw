/* expect-exit: 18 */
    .text
    .globl _start
_start:
    mov x1, #12
    mov x2, #30
    cmp x1, x2
    b.lt b_larger
    sub x0, x1, x2
    b done
b_larger:
    sub x0, x2, x1
done:
    mov x8, #93
    svc #0
