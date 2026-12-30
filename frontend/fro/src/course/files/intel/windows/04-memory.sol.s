/* expect-exit: 95 */
    .intel_syntax noprefix
    .data
x:  .quad 5
y:  .quad 9

    .text
    .globl _start
_start:
    sub rsp, 40
    mov rax, [rip + x]
    mov rbx, [rip + y]
    mov [rip + x], rbx
    mov [rip + y], rax

    mov rcx, [rip + x]
    imul rcx, rcx, 10
    add rcx, [rip + y]
    call ExitProcess
