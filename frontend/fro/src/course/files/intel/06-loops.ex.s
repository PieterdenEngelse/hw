# Exercise: the text below ends with a zero byte instead of a known length.
# Count its bytes with a loop (stop at the zero), then write it out with
# that count as the length.
    .intel_syntax noprefix
    .data
text:   .asciz "loops are fun\n"    # .asciz adds the zero byte

    .text
    .globl _start
_start:
    lea rsi, [rip + text]
    mov rdx, 0          # the count
    # TODO: loop: load the byte at [rsi + rdx] (movzx eax, byte ptr [...]),
    #       stop when it is 0, otherwise add 1 to rdx and go again

    mov rax, 1
    mov rdi, 1
    syscall             # write(1, rsi, rdx)

    mov rax, 60
    mov rdi, 0
    syscall
