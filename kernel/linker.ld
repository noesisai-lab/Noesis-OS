ENTRY(_start)

SECTIONS {
  . = 0x40000000;

  .text : {
    KEEP(*(.text._start))
    *(.text*)
  }

  .rodata : {
    *(.rodata*)
  }

  .data : {
    *(.data*)
  }

  .bss (NOLOAD) : {
    __bss_start = .;
    *(.bss*) *(.sbss*) *(COMMON)
    __bss_end = .;
  }

  /* Simple static stack: 128 KiB */
  . = ALIGN(16);
  __stack_base = .;
  . += 0x00020000;
  __stack_start = .;
}
