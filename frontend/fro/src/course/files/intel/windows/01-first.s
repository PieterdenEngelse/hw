/* expect-exit: 42 */
# The smallest program that does something: it ends itself with exit code 42.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40         # stack room that Windows functions expect (see the lesson)
    mov rcx, 42         # first argument: the exit code
    call ExitProcess    # ask Windows to end the program
