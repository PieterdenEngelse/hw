/* expect-exit: 42 */
# Load two numbers from memory, add them, store the sum, load it back.
    .intel_syntax noprefix
    .data
a:  .quad 20            # .quad: 8 bytes, one 64-bit number
b:  .quad 22
sum: .quad 0

    .text
    .globl _start
_start:
    sub rsp, 40
    mov rax, [rip + a]      # load: rax = the 8 bytes at a
    add rax, [rip + b]      # add the 8 bytes at b
    mov [rip + sum], rax    # store rax at sum

    mov rcx, [rip + sum]    # load it back as the exit code
    call ExitProcess
