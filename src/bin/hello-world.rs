#![no_main]
#![no_std]

use core::arch::asm;

#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
  unsafe {
    static MSG: &[u8] = b"hello world\n";
    asm!(
      "syscall",
      in("rax") 1_usize,      // SYS_write
      in("rdi") 1_usize,      // fd = stdout
      in("rsi") MSG.as_ptr(), // buf
      in("rdx") MSG.len(),    // count
      lateout("rax") _,
      lateout("rcx") _,
      lateout("r11") _,
    );
  }

  unsafe {
    asm!(
      "syscall",
      in("rax") 60_usize, // SYS_exit
      in("rdi") 0_usize,  // status code
      options(noreturn)
    );
  }
}
