/* expect-out: 1234\n */
/* expect-exit: 0 */
# Print the number 1234 in decimal: divide by 10 again and again; each
# remainder is the next digit from the right.
    .intel_syntax noprefix
    .bss
buf:    .skip 32        # 32 bytes of zeroed space

    .text
    .globl _start
_start:
    mov rax, 1234       # the number to print
    lea rsi, [rip + buf + 32] # start at the end of the buffer
    dec rsi
    mov byte ptr [rsi], 10    # a newline last
    mov rcx, 10
digit:
    xor edx, edx        # div divides rdx:rax, so rdx must be 0
    div rcx             # rax = rax / 10, rdx = rax % 10
    add dl, '0'         # 0..9 -> the characters '0'..'9'
    dec rsi
    mov [rsi], dl
    test rax, rax       # anything left?
    jnz digit

    lea rdx, [rip + buf + 32]
    sub rdx, rsi        # length = end - first digit
    mov rax, 1
    mov rdi, 1
    syscall

    mov rax, 60
    mov rdi, 0
    syscall
