/* expect-out: Assembly!\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
msg:    .ascii "Assembly!\n"
    .equ len, . - msg

    .text
    .globl _start
_start:
    mov rax, 1
    mov rdi, 1
    lea rsi, [rip + msg]
    mov rdx, len
    syscall

    mov rax, 60
    mov rdi, 0
    syscall
