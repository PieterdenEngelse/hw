# Exercise: write the function print, which writes the zero-terminated
# text whose address is in rdi. Then the program prints two lines.
    .intel_syntax noprefix
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"

    .text
    .globl _start
_start:
    lea rdi, [rip + one]
    call print
    lea rdi, [rip + two]
    call print

    mov rax, 60
    mov rdi, 0
    syscall

# print(rdi = address of zero-terminated text)
print:
    # TODO: count the bytes (as in the loops lesson), then
    #       write(1, rdi, count) - mind that write wants the address in rsi
    ret
