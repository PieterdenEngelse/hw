/* expect-exit: 18 */
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rbx, 12
    mov rcx, 30
    cmp rbx, rcx
    jl b_larger
    mov rdi, rbx
    sub rdi, rcx
    jmp done
b_larger:
    mov rdi, rcx
    sub rdi, rbx
done:
    mov rax, 60
    syscall
