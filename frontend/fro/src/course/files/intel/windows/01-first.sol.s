/* expect-exit: 7 */
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rcx, 7
    call ExitProcess
