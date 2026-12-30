/* expect-exit: 44 */
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rbx, 7
    imul rbx, rbx, 8
    mov rcx, 100
    sub rcx, rbx

    call ExitProcess
