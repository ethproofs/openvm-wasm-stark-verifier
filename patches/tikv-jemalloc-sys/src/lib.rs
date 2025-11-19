// Stub implementation of tikv-jemalloc-sys for WASM compatibility
// This provides stub FFI functions for WASM targets where jemalloc is not available

#![allow(non_camel_case_types)]

use std::alloc;

// Re-export commonly used types
pub use std::ffi::{c_void, c_int};

#[cfg(target_arch = "wasm32")]
pub mod ffi {
    use std::ffi::{c_void, c_int};
    use std::alloc;
    use std::mem::Layout;

    // Constants
    pub const MALLOCX_LG_ALIGN_SHIFT: i32 = 0;
    pub const MALLOCX_ALIGN_SHIFT: i32 = 1;
    pub const MALLOCX_ZERO_SHIFT: i32 = 10;

    #[allow(non_snake_case)]
    pub fn MALLOCX_ALIGN(align: usize) -> i32 {
        if align == 0 {
            0
        } else {
            // Calculate the highest set bit
            let mut v = align;
            let mut result = 0;
            while v > 1 {
                v >>= 1;
                result += 1;
            }
            (result << 1) | 0
        }
    }

    #[allow(non_snake_case)]
    pub fn MALLOCX_ZERO() -> i32 {
        1 << MALLOCX_ZERO_SHIFT
    }

    // ALIGNOF_MAX_ALIGN_T - the largest standard alignment
    pub const ALIGNOF_MAX_ALIGN_T: usize = 16;

    // Stub implementations of jemalloc functions
    // These delegate to Rust's standard allocator on WASM

    #[no_mangle]
    pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
        if size == 0 {
            return std::ptr::null_mut();
        }
        let layout = Layout::from_size_align_unchecked(size, 1);
        alloc::alloc(layout) as *mut c_void
    }

    #[no_mangle]
    pub unsafe extern "C" fn free(_ptr: *mut c_void) {
        // In WASM, we accept some memory leaks for simplicity
        // The C FFI doesn't give us size information, so safe deallocation is impossible
        // This is acceptable for one-time deserialization operations
    }

    #[no_mangle]
    pub unsafe extern "C" fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void {
        if size == 0 {
            if !ptr.is_null() {
                free(ptr);
            }
            return std::ptr::null_mut();
        }

        let new_layout = Layout::from_size_align_unchecked(size, 1);
        if ptr.is_null() {
            alloc::alloc(new_layout) as *mut c_void
        } else {
            // We don't know the original size, use a conservative estimate
            let old_layout = Layout::new::<u8>();
            alloc::realloc(ptr as *mut u8, old_layout, size) as *mut c_void
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut c_void {
        let total_size = count.saturating_mul(size);
        if total_size == 0 {
            return std::ptr::null_mut();
        }
        let layout = Layout::from_size_align_unchecked(total_size, 1);
        alloc::alloc_zeroed(layout) as *mut c_void
    }

    #[no_mangle]
    pub unsafe extern "C" fn mallocx(size: usize, _flags: i32) -> *mut c_void {
        malloc(size)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rallocx(ptr: *mut c_void, size: usize, _flags: i32) -> *mut c_void {
        realloc(ptr, size)
    }

    #[no_mangle]
    pub unsafe extern "C" fn xallocx(ptr: *mut c_void, size: usize, _extra: usize, _flags: i32) -> usize {
        if ptr.is_null() {
            return 0;
        }
        size
    }

    #[no_mangle]
    pub unsafe extern "C" fn sdallocx(ptr: *mut c_void, _size: usize, _flags: i32) {
        if !ptr.is_null() {
            let layout = Layout::new::<u8>();
            alloc::dealloc(ptr as *mut u8, layout);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn malloc_usable_size(ptr: *const c_void) -> usize {
        if ptr.is_null() {
            0
        } else {
            // Return a conservative estimate
            1
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn nallocx(size: usize, _flags: i32) -> usize {
        size
    }

    // Version info
    pub const JEMALLOC_VERSION: &str = "5.3.0-stub-wasm";

    // Stats functions (stubs)
    #[no_mangle]
    pub unsafe extern "C" fn malloc_stats_print(_write: *const c_void, _cbopaque: *mut c_void, _opts: *const u8) {
        // No-op
    }

    #[no_mangle]
    pub unsafe extern "C" fn mallctl(_name: *const u8, _oldp: *mut c_void, _oldlenp: *mut usize,
                                     _newp: *mut c_void, _newlen: usize) -> c_int {
        -1 // EINVAL
    }
}

#[cfg(not(target_arch = "wasm32"))]
compile_error!("This stub should only be used for WASM targets. For native targets, use the real tikv-jemalloc-sys crate.");

// Public re-exports for use as lib
#[cfg(target_arch = "wasm32")]
pub use ffi::*;

// Also export at crate level for direct access
#[cfg(target_arch = "wasm32")]
pub mod __static {
    pub use super::ffi::{ALIGNOF_MAX_ALIGN_T, MALLOCX_LG_ALIGN_SHIFT, MALLOCX_ALIGN_SHIFT, MALLOCX_ZERO_SHIFT};
}

#[cfg(target_arch = "wasm32")]
pub use __static::*;
