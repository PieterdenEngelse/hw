/* expect-exit: 7 */
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rax, 60
    mov rdi, 7
    syscall
