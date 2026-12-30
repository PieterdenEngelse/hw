/* expect-exit: 55 */
// Add 1 + 2 + ... + 10 with a loop.
    .text
    .globl _start
_start:
    mov x0, #0          // the sum
    mov x1, #1          // the counter
again:
    add x0, x0, x1
    add x1, x1, #1
    cmp x1, #10
    b.le again          // loop while x1 <= 10

    mov x8, #93
    svc #0
