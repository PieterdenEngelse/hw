/* expect-out: 5050\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .bss
buf:    .skip 32

    .text
    .globl _start
_start:
    mov rax, 0
    mov rcx, 1
sum:
    add rax, rcx
    inc rcx
    cmp rcx, 100
    jle sum

    lea rsi, [rip + buf + 32]
    dec rsi
    mov byte ptr [rsi], 10
    mov rcx, 10
digit:
    xor edx, edx
    div rcx
    add dl, '0'
    dec rsi
    mov [rsi], dl
    test rax, rax
    jnz digit

    lea rdx, [rip + buf + 32]
    sub rdx, rsi
    mov rax, 1
    mov rdi, 1
    syscall

    mov rax, 60
    mov rdi, 0
    syscall
