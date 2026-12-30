# Exercise: end the program with exit code 7.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rcx, 0          # TODO: the exit code should be 7
    call ExitProcess
