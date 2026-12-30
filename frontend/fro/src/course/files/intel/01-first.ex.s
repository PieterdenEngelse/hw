# Exercise: end the program with exit code 7.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rax, 60
    mov rdi, 0          # TODO: the exit code should be 7
    syscall
