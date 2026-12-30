# Exercise: exit with the distance between a and b: a - b when a is
# larger, b - a otherwise. For 12 and 30 that is 18.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rbx, 12         # a
    mov rdx, 30         # b
    # TODO: compare, branch, subtract; leave the answer in rcx

    call ExitProcess
