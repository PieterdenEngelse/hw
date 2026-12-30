/* expect-exit: 30 */
# (6 + 4) * 3, returned as the exit code.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rbx, 6
    add rbx, 4          # rbx = rbx + 4  -> 10
    imul rbx, rbx, 3    # rbx = rbx * 3  -> 30

    mov rax, 60
    mov rdi, rbx        # exit with the result
    syscall
