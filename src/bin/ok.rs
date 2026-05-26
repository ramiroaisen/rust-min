#![no_main]
#![no_std]

use core::arch::asm;

#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
  unsafe {
    asm!(
      "syscall",
      in("rax") 60_usize, // SYS_exit
      in("rdi") 0_usize,  // status code 0 (ok)
      options(noreturn)
    );
  }
}
