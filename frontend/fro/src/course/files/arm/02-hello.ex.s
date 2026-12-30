// Exercise: print "Assembly!" on its own line, then exit with code 0.
    .data
msg:    .ascii "TODO\n"
    .equ len, . - msg

    .text
    .globl _start
_start:
    // TODO: the write system call (x8, x0, x1, x2, then svc #0)

    mov x8, #93
    mov x0, #0
    svc #0
