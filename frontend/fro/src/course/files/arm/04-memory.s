/* expect-exit: 42 */
// Load two numbers from memory, add them, store the sum, load it back.
    .data
a:  .quad 20            // .quad: 8 bytes, one 64-bit number
b:  .quad 22
sum: .quad 0

    .text
    .globl _start
_start:
    ldr x4, =a          // x4 = the ADDRESS of a
    ldr x1, [x4]        // load: x1 = the 8 bytes at that address
    ldr x2, [x4, #8]    // b is 8 bytes further on
    add x1, x1, x2
    str x1, [x4, #16]   // store x1 at sum, 16 bytes after a

    ldr x0, [x4, #16]   // load it back as the exit code
    mov x8, #93
    svc #0
