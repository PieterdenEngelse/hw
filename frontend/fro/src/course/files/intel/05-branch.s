/* expect-exit: 31 */
# Exit with the larger of two numbers.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rbx, 17
    mov rcx, 31
    mov rdi, rbx        # guess: the first one is larger
    cmp rbx, rcx        # compare: sets the flags from rbx - rcx
    jge done            # jump if rbx >= rcx: the guess was right
    mov rdi, rcx        # otherwise the second one
done:
    mov rax, 60
    syscall
