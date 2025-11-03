// Empty: kmain is in lib.rs; start.S calls it.
// This module exists to document the control flow:
//
//  _start (start.S) -> set SP -> kmain() -> init UART -> print -> idle
