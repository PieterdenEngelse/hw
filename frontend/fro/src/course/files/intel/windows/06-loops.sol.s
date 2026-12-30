/* expect-out: loops are fun\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
text:   .asciz "loops are fun\n"

    .text
    .globl _start
_start:
    sub rsp, 56
    mov rcx, -11
    call GetStdHandle
    mov rbx, rax

    lea rdx, [rip + text]
    mov r8, 0
count:
    movzx eax, byte ptr [rdx + r8]
    cmp eax, 0
    je counted
    inc r8
    jmp count
counted:
    mov rcx, rbx
    lea r9, [rsp + 40]
    mov qword ptr [rsp + 32], 0
    call WriteFile

    mov rcx, 0
    call ExitProcess
