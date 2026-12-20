// SPDX-License-Identifier: BSD-3-Clause
#![no_std]
#![no_main]

#[cfg(core_only)]
#[path = "../src/offline.rs"]
pub mod offline;

#[cfg(elp)]
#[path = "../examples/support/full_elp.rs"]
mod lunar;
#[cfg(vsop)]
#[allow(dead_code)]
#[path = "../examples/support/full_vsop87e.rs"]
mod planets;

use core::hint::black_box;

#[no_mangle]
pub extern "C" fn probe() -> ! {
    #[cfg(bundled_time)]
    use siderust_archive::offline;
    #[cfg(any(core_only, bundled_time))]
    {
        black_box(offline::bundled_delta_t().bracket(black_box(61314.0))).ok();
        black_box(&offline::snapshot::UTC_TAI_SEGMENTS);
    }
    #[cfg(not(any(core_only, bundled_time)))]
    let jd = black_box(2_460_000.0);
    #[cfg(vsop)]
    black_box(planets::earth(jd));
    #[cfg(elp)]
    black_box(lunar::moon(jd));
    #[cfg(vsop_compact)]
    black_box(siderust_archive::vsop_compact::try_earth(jd)).ok();
    #[cfg(elp_compact)]
    black_box(siderust_archive::elp_compact::try_moon_geocentric(jd)).ok();
    loop {
        core::hint::spin_loop()
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop()
    }
}

// Archive's manifest and owned APIs link alloc even with defaults disabled.
// SAFETY: every request fails, so there are no live blocks to deallocate.
#[cfg(not(core_only))]
mod allocator {
    use core::alloc::{GlobalAlloc, Layout};

    #[global_allocator]
    static ALLOCATOR: Reject = Reject;
    struct Reject;
    // SAFETY: null signals failure for every layout. No pointer is handed out.
    unsafe impl GlobalAlloc for Reject {
        unsafe fn alloc(&self, _: Layout) -> *mut u8 {
            core::ptr::null_mut()
        }
        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
    }
}
