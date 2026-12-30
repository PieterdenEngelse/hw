/* expect-out: one\ntwo\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"

    .text
    .globl _start
_start:
    sub rsp, 40
    lea rcx, [rip + one]
    call print
    lea rcx, [rip + two]
    call print

    mov rcx, 0
    call ExitProcess

print:
    push rbx
    sub rsp, 48
    mov rbx, rcx
    mov rcx, -11
    call GetStdHandle
    mov rcx, rax
    mov rdx, rbx
    mov r8, 0
count:
    movzx eax, byte ptr [rdx + r8]
    cmp eax, 0
    je counted
    inc r8
    jmp count
counted:
    lea r9, [rsp + 40]
    mov qword ptr [rsp + 32], 0
    call WriteFile
    add rsp, 48
    pop rbx
    ret
