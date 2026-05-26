#![no_main]
#![no_std]

use core::mem::MaybeUninit;
use core::arch::asm;

#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
  let mut buf: [u8; 64] = unsafe { core::mem::transmute([MaybeUninit::<u8>::uninit(); 64]) };
  let mut n: isize;

  loop {
    unsafe {
      asm!(
        "syscall",
        in("rax") 0_usize,          // SYS_read
        in("rdi") 0_usize,          // fd = stdin
        in("rsi") buf.as_mut_ptr(), // buf
        in("rdx") buf.len(),        // count
        lateout("rax") n,
        lateout("rcx") _,
        lateout("r11") _,
      );
    }

    unsafe {
      asm!(
        "syscall",
        in("rax") 1_usize,      // SYS_write
        in("rdi") 1_usize,      // fd = stdout
        in("rsi") buf.as_ptr(), // buf
        in("rdx") n as usize,   // count (bytes read)
        lateout("rax") _,
        lateout("rcx") _,
        lateout("r11") _,
      );
    }
  }
}
