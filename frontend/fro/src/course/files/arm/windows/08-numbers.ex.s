// Exercise: add up 1 + 2 + ... + 100 with a loop, then print the sum in
// decimal with a newline (the example's digit loop).
    .data
written: .quad 0
    .bss
buf:    .skip 32

    .text
    .globl _start
_start:
    mov x0, #0
    // TODO: the loop that adds 1..100 into x0

    // TODO: the digit loop from the example, then GetStdHandle and WriteFile

    mov x0, #0
    bl ExitProcess
