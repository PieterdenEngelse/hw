/* expect-out: one\ntwo\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"

    .text
    .globl _start
_start:
    lea rdi, [rip + one]
    call print
    lea rdi, [rip + two]
    call print

    mov rax, 60
    mov rdi, 0
    syscall

print:
    mov rsi, rdi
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
    ret
