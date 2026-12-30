# Exercise: compute 100 - 7 * 8 and exit with the result (44).
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rbx, 7
    # TODO: multiply rbx by 8
    mov rcx, 100
    # TODO: subtract rbx from rcx

    call ExitProcess    # the exit code is in rcx
