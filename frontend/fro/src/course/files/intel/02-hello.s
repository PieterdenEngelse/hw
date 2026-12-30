/* expect-out: Hello, world!\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
msg:    .ascii "Hello, world!\n"
    .equ len, . - msg   # . is "here": the length is here minus the start

    .text
    .globl _start
_start:
    mov rax, 1          # 1 = write
    mov rdi, 1          # to file 1: standard output
    lea rsi, [rip + msg] # the address of the text
    mov rdx, len        # how many bytes
    syscall

    mov rax, 60         # exit(0)
    mov rdi, 0
    syscall
