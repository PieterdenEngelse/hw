/* expect-exit: 42 */
# The smallest program that does something: it ends itself with exit code 42.
    .intel_syntax noprefix
    .text
    .globl _start
_start:
    mov rax, 60         # 60 = the "exit" system call
    mov rdi, 42         # first argument: the exit code
    syscall             # ask Linux to do it
