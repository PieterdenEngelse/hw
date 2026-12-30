// Exercise: exit with the distance between a and b: a - b when a is
// larger, b - a otherwise. For 12 and 30 that is 18.
    .text
    .globl _start
_start:
    mov x1, #12         // a
    mov x2, #30         // b
    // TODO: compare, branch, subtract; leave the answer in x0

    mov x8, #93
    svc #0
