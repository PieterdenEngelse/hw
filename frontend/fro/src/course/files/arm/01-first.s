/* expect-exit: 42 */
// The smallest program that does something: it ends itself with exit code 42.
    .text
    .globl _start
_start:
    mov x8, #93         // 93 = the "exit" system call
    mov x0, #42         // first argument: the exit code
    svc #0              // ask Linux to do it
