/* expect-exit: 31 */
// Exit with the larger of two numbers.
    .text
    .globl _start
_start:
    mov x1, #17
    mov x2, #31
    mov x0, x1          // guess: the first one is larger
    cmp x1, x2          // compare: sets the flags from x1 - x2
    b.ge done           // branch if x1 >= x2: the guess was right
    mov x0, x2          // otherwise the second one
done:
    mov x8, #93
    svc #0
