/* expect-exit: 55 */
# Add 1 + 2 + ... + 10 with a loop.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rdi, 0          # the sum
    mov rcx, 1          # the counter
again:
    add rdi, rcx
    inc rcx             # rcx = rcx + 1
    cmp rcx, 10
    jle again           # loop while rcx <= 10

    mov rax, 60
    syscall
