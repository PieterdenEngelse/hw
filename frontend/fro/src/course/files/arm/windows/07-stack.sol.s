/* expect-out: one\ntwo\n */
/* expect-exit: 0 */
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"
written: .quad 0

    .text
    .globl _start
_start:
    ldr x0, =one
    bl print
    ldr x0, =two
    bl print
    mov x0, #0
    bl ExitProcess

print:
    stp x29, x30, [sp, #-32]!
    str x19, [sp, #16]
    mov x19, x0
    mov x0, #-11
    bl GetStdHandle
    mov x1, x19
    mov x2, #0
count:
    ldrb w3, [x1, x2]
    cbz w3, counted
    add x2, x2, #1
    b count
counted:
    ldr x3, =written
    mov x4, #0
    bl WriteFile
    ldr x19, [sp, #16]
    ldp x29, x30, [sp], #32
    ret
