# Exercise: swap the values of x and y in memory, then exit with
# x * 10 + y. After the swap that is 95.
    .intel_syntax noprefix
    .data
x:  .quad 5
y:  .quad 9

    .text
    .globl _start
_start:
    sub rsp, 40
    # TODO: load x and y into two registers, store each into the other

    mov rcx, [rip + x]
    imul rcx, rcx, 10
    add rcx, [rip + y]
    call ExitProcess
