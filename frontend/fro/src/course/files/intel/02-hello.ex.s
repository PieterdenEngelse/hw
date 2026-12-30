# Exercise: print "Assembly!" on its own line, then exit with code 0.
    .intel_syntax noprefix
    .data
msg:    .ascii "TODO\n"
    .equ len, . - msg

    .text
    .globl _start
_start:
    # TODO: the write system call (rax, rdi, rsi, rdx, then syscall)

    mov rax, 60
    mov rdi, 0
    syscall
