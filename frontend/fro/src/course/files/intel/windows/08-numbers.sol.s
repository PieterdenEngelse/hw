/* expect-out: 5050\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .bss
buf:    .skip 32

    .text
    .globl _start
_start:
    sub rsp, 56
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

    lea rdi, [rip + buf + 32]
    sub rdi, rsi
    mov rcx, -11
    call GetStdHandle
    mov rcx, rax
    mov rdx, rsi
    mov r8, rdi
    lea r9, [rsp + 40]
    mov qword ptr [rsp + 32], 0
    call WriteFile

    mov rcx, 0
    call ExitProcess
