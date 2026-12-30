// Exercise: end the program with exit code 7.
    .text
    .globl _start
_start:
    mov x0, #0          // TODO: the exit code should be 7
    bl ExitProcess
