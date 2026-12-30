/* expect-out: loops are fun\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
text:   .asciz "loops are fun\n"

    .text
    .globl _start
_start:
    lea rsi, [rip + text]
    mov rdx, 0
count:
    movzx eax, byte ptr [rsi + rdx]
    cmp eax, 0
    je counted
    inc rdx
    jmp count
counted:
    mov rax, 1
    mov rdi, 1
    syscall

    mov rax, 60
    mov rdi, 0
    syscall
