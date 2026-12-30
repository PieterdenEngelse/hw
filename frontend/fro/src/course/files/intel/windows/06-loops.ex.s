# Exercise: the text below ends with a zero byte instead of a known length.
# Count its bytes with a loop (stop at the zero), then write it out with
# that count as the length.
    .intel_syntax noprefix
    .data
text:   .asciz "loops are fun\n"    # .asciz adds the zero byte

    .text
    .globl _start
_start:
    sub rsp, 56
    mov rcx, -11
    call GetStdHandle
    mov rbx, rax        # the handle, in rbx: Windows functions leave it alone

    lea rdx, [rip + text]
    mov r8, 0           # the count
    # TODO: loop: load the byte at [rdx + r8] (movzx eax, byte ptr [...]),
    #       stop when it is 0, otherwise add 1 to r8 and go again

    mov rcx, rbx
    lea r9, [rsp + 40]
    mov qword ptr [rsp + 32], 0
    call WriteFile      # WriteFile(handle, rdx, r8, ...)

    mov rcx, 0
    call ExitProcess
