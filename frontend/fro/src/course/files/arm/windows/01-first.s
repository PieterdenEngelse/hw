/* expect-exit: 42 */
// The smallest program that does something: it ends itself with exit code 42.
    .text
    .globl _start
_start:
    mov x0, #42         // first argument: the exit code
    bl ExitProcess      // ask Windows to end the program
