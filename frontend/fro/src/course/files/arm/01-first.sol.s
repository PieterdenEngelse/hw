/* expect-exit: 7 */
    .text
    .globl _start
_start:
    mov x8, #93
    mov x0, #7
    svc #0
