/* expect-exit: 7 */
    .text
    .globl _start
_start:
    mov x0, #7
    bl ExitProcess
