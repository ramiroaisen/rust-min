#![no_main]
#![no_std]

// #[panic_handler]
// fn panic(_info: &core::panic::PanicInfo) -> ! {
//     loop {}
// }

#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
    // const MSG: &[u8] = b"hello world\n";

    // unsafe {
    //     core::arch::asm!(
    //         "syscall",
    //         in("rax") 1_usize,      // SYS_write
    //         in("rdi") 1_usize,      // fd = stdout
    //         in("rsi") MSG.as_ptr(), // buf
    //         in("rdx") MSG.len(),    // count
    //         lateout("rax") _,
    //         lateout("rcx") _,
    //         lateout("r11") _,
    //     );
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") 60_usize, // SYS_exit
            in("rdi") 0_usize,  // status code
            options(noreturn)
        );
    }
}
