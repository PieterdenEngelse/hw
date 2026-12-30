/* expect-exit: 30 */
// (6 + 4) * 3, returned as the exit code.
    .text
    .globl _start
_start:
    mov x1, #6
    add x1, x1, #4      // x1 = x1 + 4  -> 10
    mov x2, #3
    mul x1, x1, x2      // x1 = x1 * x2 -> 30 (mul takes no number, only registers)

    mov x0, x1          // exit with the result
    mov x8, #93
    svc #0
