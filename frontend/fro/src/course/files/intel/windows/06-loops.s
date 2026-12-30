/* expect-exit: 55 */
# Add 1 + 2 + ... + 10 with a loop.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rcx, 0          # the sum
    mov rbx, 1          # the counter
again:
    add rcx, rbx
    inc rbx             # rbx = rbx + 1
    cmp rbx, 10
    jle again           # loop while rbx <= 10

    call ExitProcess    # the sum in rcx is the exit code
