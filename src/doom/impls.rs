use core::{ffi::{CStr, c_void}, ptr::NonNull, sync::atomic::Ordering};

use uefi::boot::MemoryType;

use core::fmt::Write;
use crate::{DRIVER, bindings::{self, doom_seek_t, doom_seek_t_DOOM_SEEK_CUR, doom_seek_t_DOOM_SEEK_END, doom_seek_t_DOOM_SEEK_SET}, doom::wad::{DOOM_WAD, WAD_OFFSET}, print, println};

type c_str = *const core::ffi::c_char;
type c_str_mut = *mut core::ffi::c_char;

static HOME: &[u8] = b"home";
static FILE: &[u8] = &[0_u8; 1024];

pub extern "C" fn print_fn(str: c_str) {
    unsafe {
         let cstr = CStr::from_ptr(str);


        print!("{}", cstr.to_str().expect("Invalid print")); 
    }
}



/*
pub type doom_malloc_fn = ::core::option::Option<
    unsafe extern "C" fn(size: ::core::ffi::c_int) -> *mut ::core::ffi::c_void,
>;

pub type doom_free_fn = ::core::option::Option<unsafe extern "C" fn(ptr: *mut ::core::ffi::c_void)>;



pub type doom_eof_fn = ::core::option::Option<
    unsafe extern "C" fn(handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;

pub type doom_open_fn = ::core::option::Option<
    unsafe extern "C" fn(
        filename: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void,
>;

pub type doom_close_fn =
    ::core::option::Option<unsafe extern "C" fn(handle: *mut ::core::ffi::c_void)>;

pub type doom_read_fn = ::core::option::Option<
    unsafe extern "C" fn(
        handle: *mut ::core::ffi::c_void,
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type doom_write_fn = ::core::option::Option<
    unsafe extern "C" fn(
        handle: *mut ::core::ffi::c_void,
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;

pub type doom_seek_fn = ::core::option::Option<
    unsafe extern "C" fn(
        handle: *mut ::core::ffi::c_void,
        offset: ::core::ffi::c_int,
        origin: doom_seek_t,
    ) -> ::core::ffi::c_int,
>;

pub type doom_eof_fn = ::core::option::Option<
    unsafe extern "C" fn(handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;

*/

pub extern "C" fn eof(handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    (WAD_OFFSET.load(core::sync::atomic::Ordering::SeqCst) == DOOM_WAD.len()) as i32
}

pub extern "C" fn tell(handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    WAD_OFFSET.load(core::sync::atomic::Ordering::SeqCst) as i32
}



pub extern "C" fn open_fn(_filename: c_str, _mode: c_str) -> *mut core::ffi::c_void {
    let cstr = unsafe { CStr::from_ptr(_filename) };
    let cstr = cstr.to_str().unwrap();

    if cstr == "home/.doomrc" {
        println!("Skip: {cstr}");
        return core::ptr::null_mut();
    }
    
    println!("Open: {cstr}");


    FILE.as_ptr() as *mut core::ffi::c_void

}

pub extern "C" fn close_fn(handle: *mut core::ffi::c_void) {}

pub unsafe extern "C" fn read_fn(
    _handle: *mut core::ffi::c_void,
    buf: *mut core::ffi::c_void,
    count: core::ffi::c_int,
) -> core::ffi::c_int {
    if buf.is_null() || count <= 0 {
        return 0;
    }

    let requested_bytes = count as usize;
    let current_offset = WAD_OFFSET.load(Ordering::SeqCst);
    let total_len = DOOM_WAD.len();

    if current_offset >= total_len {
        return 0;
    }

    let available_bytes = total_len - current_offset;
    let bytes_to_read = core::cmp::min(requested_bytes, available_bytes);

    let src_ptr = DOOM_WAD.as_ptr().add(current_offset);
    core::ptr::copy_nonoverlapping(src_ptr, buf as *mut u8, bytes_to_read);

    WAD_OFFSET.store(current_offset + bytes_to_read, Ordering::SeqCst);

    bytes_to_read as core::ffi::c_int
}


pub extern "C" fn write_fn(handle: *mut core::ffi::c_void, buf: *const core::ffi::c_void, count: core::ffi::c_int) -> core::ffi::c_int {
    0
}

pub extern "C" fn seek_fn(        
        handle: *mut ::core::ffi::c_void,
        offset: ::core::ffi::c_int,
        origin: doom_seek_t,
) -> core::ffi::c_int {
    let offset = offset as usize;

    let old_offset = WAD_OFFSET.load(core::sync::atomic::Ordering::SeqCst);

    let new_offset = match origin {
        doom_seek_t_DOOM_SEEK_SET => {
            offset
        },
        doom_seek_t_DOOM_SEEK_END => {
            old_offset - offset
        },
        doom_seek_t_DOOM_SEEK_CUR => {
            old_offset + offset
        },
        _ => offset,
    };

    WAD_OFFSET.store(new_offset, core::sync::atomic::Ordering::SeqCst);

    0
}






pub extern "C" fn malloc_fn(size: core::ffi::c_int) -> *mut core::ffi::c_void {
    if size <= 0 {
        return core::ptr::null_mut();
    }

    let a = uefi::boot::allocate_pool(MemoryType::LOADER_DATA, size as usize).expect("Cannot allocate memory").as_ptr();
    

    unsafe {
        core::ptr::write_bytes(a, 0, size as usize);
    }

    a as *mut core::ffi::c_void
}

pub extern "C" fn free_fn(ptr: *mut core::ffi::c_void) {
    if ptr.is_null() {
        return;
    }

    unsafe { 
        uefi::boot::free_pool(NonNull::new(ptr as *mut u8).expect("Cannot convert raw pointer to NonNull")).expect("Cannot freed memory");
    }
}

pub extern "C" fn get_env_fn(str: c_str) -> c_str_mut {
    unsafe {
        let cstr = CStr::from_ptr(str);
        let s = cstr.to_str().expect("Invalid env var");

        match s {
            "HOME" => HOME.as_ptr() as *mut i8,
            "DOOMWADDIR" => HOME.as_ptr() as *mut i8,
            t => panic!("{} does not exist", s),
        }
    } 
} 
