/* expect-out: loops are fun\n */
/* expect-exit: 0 */
    .data
text:   .asciz "loops are fun\n"

    .text
    .globl _start
_start:
    ldr x1, =text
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

    mov x8, #93
    mov x0, #0
    svc #0
