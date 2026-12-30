/* expect-out: loops are fun\n */
/* expect-exit: 0 */
    .data
text:   .asciz "loops are fun\n"
written: .quad 0

    .text
    .globl _start
_start:
    mov x0, #-11
    bl GetStdHandle
    ldr x1, =text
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

    mov x0, #0
    bl ExitProcess
