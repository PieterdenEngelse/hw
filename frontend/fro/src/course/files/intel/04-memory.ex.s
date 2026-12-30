# Exercise: swap the values of x and y in memory, then exit with
# x * 10 + y. After the swap that is 95.
    .intel_syntax noprefix
    .data
x:  .quad 5
y:  .quad 9

    .text
    .globl _start
_start:
    # TODO: load x and y into two registers, store each into the other

    mov rdi, [rip + x]
    imul rdi, rdi, 10
    add rdi, [rip + y]
    mov rax, 60
    syscall
