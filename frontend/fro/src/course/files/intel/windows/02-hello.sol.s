/* expect-out: Assembly!\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
msg:    .ascii "Assembly!\n"
    .equ len, . - msg

    .text
    .globl _start
_start:
    sub rsp, 56
    mov rcx, -11
    call GetStdHandle

    mov rcx, rax
    lea rdx, [rip + msg]
    mov r8, len
    lea r9, [rsp + 40]
    mov qword ptr [rsp + 32], 0
    call WriteFile

    mov rcx, 0
    call ExitProcess
