# Exercise: write the function print, which writes the zero-terminated
# text whose address is in rcx. Then the program prints two lines.
    .intel_syntax noprefix
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"

    .text
    .globl _start
_start:
    sub rsp, 40
    lea rcx, [rip + one]
    call print
    lea rcx, [rip + two]
    call print

    mov rcx, 0
    call ExitProcess

# print(rcx = address of zero-terminated text)
print:
    push rbx            # rbx belongs to the caller: save it
    sub rsp, 48         # 32 for Windows, the 5th argument, the count
    mov rbx, rcx        # the address, kept in rbx across the calls
    # TODO: GetStdHandle(-11); count the bytes at rbx (as in the loops
    #       lesson); WriteFile(handle, rbx, count, [rsp + 40], 0 at [rsp + 32])
    add rsp, 48
    pop rbx
    ret
