# Exercise: print "Assembly!" on its own line, then exit with code 0.
    .intel_syntax noprefix
    .data
msg:    .ascii "TODO\n"
    .equ len, . - msg

    .text
    .globl _start
_start:
    sub rsp, 56
    # TODO: GetStdHandle(-11), then WriteFile with the handle in rcx,
    #       rdx, r8, r9 = [rsp + 40] and 0 at [rsp + 32]

    mov rcx, 0
    call ExitProcess
