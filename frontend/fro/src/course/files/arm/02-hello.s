/* expect-out: Hello, world!\n */
/* expect-exit: 0 */
    .data
msg:    .ascii "Hello, world!\n"
    .equ len, . - msg   // . is "here": the length is here minus the start

    .text
    .globl _start
_start:
    mov x8, #64         // 64 = write
    mov x0, #1          // to file 1: standard output
    ldr x1, =msg        // the address of the text
    mov x2, #len        // how many bytes
    svc #0

    mov x8, #93         // exit(0)
    mov x0, #0
    svc #0
