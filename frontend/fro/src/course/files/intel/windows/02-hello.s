/* expect-out: Hello, world!\n */
/* expect-exit: 0 */
    .intel_syntax noprefix
    .data
msg:    .ascii "Hello, world!\n"
    .equ len, . - msg   # . is "here": the length is here minus the start

    .text
    .globl _start
_start:
    sub rsp, 56         # 32 bytes for Windows, the 5th argument, the count
    mov rcx, -11        # -11 = standard output
    call GetStdHandle   # its handle comes back in rax

    mov rcx, rax        # 1st: where to - the handle
    lea rdx, [rip + msg] # 2nd: the address of the text
    mov r8, len         # 3rd: how many bytes
    lea r9, [rsp + 40]  # 4th: where WriteFile puts how many it wrote
    mov qword ptr [rsp + 32], 0 # 5th, on the stack: 0
    call WriteFile

    mov rcx, 0          # ExitProcess(0)
    call ExitProcess
