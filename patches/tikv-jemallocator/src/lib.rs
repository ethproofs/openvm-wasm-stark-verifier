// Stub implementation of tikv-jemallocator for WASM compatibility
// This provides a no-op allocator for WASM targets where jemalloc is not available

#![allow(non_camel_case_types)]

#[cfg(target_arch = "wasm32")]
use std::alloc::{GlobalAlloc, Layout};

#[cfg(target_arch = "wasm32")]
pub struct Jemalloc;

#[cfg(target_arch = "wasm32")]
unsafe impl GlobalAlloc for Jemalloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // Use the default allocator for WASM
        std::alloc::alloc(layout)
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // Use the default allocator for WASM
        std::alloc::dealloc(ptr, layout)
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // Use the default allocator for WASM
        std::alloc::alloc_zeroed(layout)
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, old_layout: Layout, new_size: usize) -> *mut u8 {
        // Use the default allocator for WASM
        std::alloc::realloc(ptr, old_layout, new_size)
    }
}
