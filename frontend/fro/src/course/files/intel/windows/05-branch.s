/* expect-exit: 31 */
# Exit with the larger of two numbers.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rbx, 17
    mov rdx, 31
    mov rcx, rbx        # guess: the first one is larger
    cmp rbx, rdx        # compare: sets the flags from rbx - rdx
    jge done            # jump if rbx >= rdx: the guess was right
    mov rcx, rdx        # otherwise the second one
done:
    call ExitProcess
