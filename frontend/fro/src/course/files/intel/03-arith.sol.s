/* expect-exit: 44 */
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rbx, 7
    imul rbx, rbx, 8
    mov rcx, 100
    sub rcx, rbx

    mov rax, 60
    mov rdi, rcx
    syscall
