# Exercise: add up 1 + 2 + ... + 100 with a loop, then print the sum in
# decimal with a newline (the example's digit loop).
    .intel_syntax noprefix
    .bss
buf:    .skip 32

    .text
    .globl _start
_start:
    sub rsp, 56
    mov rax, 0
    # TODO: the loop that adds 1..100 into rax

    # TODO: the digit loop from the example, then GetStdHandle and WriteFile

    mov rcx, 0
    call ExitProcess
