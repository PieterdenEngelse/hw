/* expect-out: Hello, world!\n */
/* expect-exit: 0 */
    .data
msg:    .ascii "Hello, world!\n"
    .equ len, . - msg   // . is "here": the length is here minus the start
written: .quad 0        // where WriteFile puts how many bytes it wrote

    .text
    .globl _start
_start:
    mov x0, #-11        // -11 = standard output
    bl GetStdHandle     // its handle comes back in x0 - the 1st argument
    ldr x1, =msg        // 2nd: the address of the text
    mov x2, #len        // 3rd: how many bytes
    ldr x3, =written    // 4th: where to put how many it wrote
    mov x4, #0          // 5th: 0
    bl WriteFile

    mov x0, #0          // ExitProcess(0)
    bl ExitProcess
