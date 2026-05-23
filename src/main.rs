#![no_std]
#![no_main]

use core::panic::PanicInfo;

// The function that OS calls when panic happens.
// The std lib provides its own panic handler but
// since we are not using std lib so we have to
// provide one
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// There is no `main` function as it needs Rust
// runtime to call that `main` aka entry point
// of the program. We do not have Rust runtime
// on bare metal, so, `main` function do not
// make any sense. Instead, we will overwrite the
// OS entry point with our own `start` function
#[unsafe(no_mangle)] // turn off name mangling
// otherwise, the rust compiler will generate some
// random cryptic name for this function which we
// don't want
pub extern "C" fn _start() -> ! {
    loop {}
}
