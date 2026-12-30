/* expect-exit: 25 */
# A function, called twice: square(3) + square(4).
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    sub rsp, 40
    mov rcx, 3          # the argument goes in rcx
    call square         # result comes back in rax
    push rax            # keep it safe on the stack

    mov rcx, 4
    call square
    pop rbx             # the first result back
    add rax, rbx

    mov rcx, rax
    call ExitProcess

# square(rcx) -> rax
square:
    mov rax, rcx
    imul rax, rcx
    ret                 # back to just after the call
