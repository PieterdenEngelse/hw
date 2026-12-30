/* expect-exit: 95 */
    .intel_syntax noprefix
    .data
x:  .quad 5
y:  .quad 9

    .text
    .globl _start
_start:
    mov rax, [rip + x]
    mov rbx, [rip + y]
    mov [rip + x], rbx
    mov [rip + y], rax

    mov rdi, [rip + x]
    imul rdi, rdi, 10
    add rdi, [rip + y]
    mov rax, 60
    syscall
