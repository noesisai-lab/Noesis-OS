    .section .text._start
    .globl _start
_start:
    /* Set up SP from symbol provided by linker */
    adrp    x0, __stack_start
    add     x0, x0, :lo12:__stack_start
    mov     sp, x0

    /* Branch into Rust kmain */
    bl      kmain

1:  wfe
    b       1b
