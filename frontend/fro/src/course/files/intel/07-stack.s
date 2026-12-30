/* expect-exit: 25 */
# A function, called twice: square(3) + square(4).
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rdi, 3          # the argument goes in rdi
    call square         # result comes back in rax
    push rax            # keep it safe on the stack

    mov rdi, 4
    call square
    pop rbx             # the first result back
    add rax, rbx

    mov rdi, rax
    mov rax, 60
    syscall

# square(rdi) -> rax
square:
    mov rax, rdi
    imul rax, rdi
    ret                 # back to just after the call
