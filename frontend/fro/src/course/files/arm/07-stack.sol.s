/* expect-out: one\ntwo\n */
/* expect-exit: 0 */
    .data
one:    .asciz "one\n"
two:    .asciz "two\n"

    .text
    .globl _start
_start:
    ldr x0, =one
    bl print
    ldr x0, =two
    bl print

    mov x8, #93
    mov x0, #0
    svc #0

print:
    mov x1, x0
    mov x2, #0
count:
    ldrb w3, [x1, x2]
    cbz w3, counted
    add x2, x2, #1
    b count
counted:
    mov x8, #64
    mov x0, #1
    svc #0
    ret
