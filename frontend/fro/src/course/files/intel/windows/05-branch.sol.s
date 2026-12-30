/* expect-exit: 18 */
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rbx, 12
    mov rdx, 30
    cmp rbx, rdx
    jl b_larger
    mov rcx, rbx
    sub rcx, rdx
    jmp done
b_larger:
    mov rcx, rdx
    sub rcx, rbx
done:
    call ExitProcess
