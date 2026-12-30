// Exercise: print "Assembly!" on its own line, then exit with code 0.
    .data
msg:    .ascii "TODO\n"
    .equ len, . - msg
written: .quad 0

    .text
    .globl _start
_start:
    // TODO: GetStdHandle(-11), then WriteFile with the handle in x0,
    //       x1, x2, x3 = the address of written, and x4 = 0

    mov x0, #0
    bl ExitProcess
