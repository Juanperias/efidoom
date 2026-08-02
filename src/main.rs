#![no_main]
#![no_std]
#![allow(static_mut_refs)]

mod doom;
#[allow(non_upper_case_globals)]
mod bindings;
mod uart;

use core::{ffi::CStr, mem::MaybeUninit, time::Duration};
use log::info;
use uart::UartDriver;
use uefi::{prelude::*, proto::console::{gop::{GraphicsOutput, Mode}, text::Input}, table::system_table_raw};
use core::fmt::Write;

use crate::bindings::myargv;

const PORT: u16 = 0x3f8;
pub static mut DRIVER: UartDriver = UartDriver::create(PORT);

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    unsafe {
        DRIVER.init();
    }
    


    let text_handle = boot::get_handle_for_protocol::<Input>().expect("cannot get handle for text handle");
    let mut text = boot::open_protocol_exclusive::<Input>(text_handle).expect("cannot open text protocolo");

    let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>().expect("Cannot get handle for gop");
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle).unwrap();
       
    let mut mode = None;


    for i in gop.modes() {
        if i.info().resolution() == (640, 480) {
            mode = Some(i);
        }

        

        println!("{:?}", i);

    }

    gop.set_mode(mode.as_ref().unwrap());


    let mode = gop.current_mode_info();

    println!("{:?}", mode);


    let mut fb = gop.frame_buffer().as_mut_ptr();
    let slice = unsafe { core::slice::from_raw_parts_mut(fb, gop.frame_buffer().size()) };


    println!("Welcome to Efi-Doom");

    unsafe {
      
    let mut args = [
        c"doom".as_ptr() as *mut core::ffi::c_char,
    ];

        bindings::doom_set_print(Some(doom::impls::print_fn));
        bindings::doom_set_getenv(Some(doom::impls::get_env_fn));
        bindings::doom_set_malloc(Some(doom::impls::malloc_fn), Some(doom::impls::free_fn));
        bindings::doom_set_file_io(Some(doom::impls::open_fn), Some(doom::impls::close_fn), Some(doom::impls::read_fn), Some(doom::impls::write_fn), Some(doom::impls::seek_fn), Some(doom::impls::tell), Some(doom::impls::eof));


        bindings::doom_init(1, args.as_mut_ptr(), 0); 
    }

    println!("Running Efi doom");

    unsafe {
     let a = [255 as u8; 320 * 200 * 4];
    
        scale_nearest_bytes(&a, 320, 200, slice, mode.resolution().0, mode.resolution().1, 4);
    }

    let res = mode.resolution();

    loop {
        unsafe {


            bindings::doom_update();
        
            let buf = bindings::doom_get_framebuffer(1) as *const u32;
            //let buf = core::slice::from_raw_parts(buf, 320 * 200);

            

         //   for y in 0..200 {
            //let src_row = unsafe { buf.add(y * 320) };
            //let dst_row = unsafe { fb.add(y * mode.stride()) };

            unsafe {
                core::ptr::copy_nonoverlapping(buf, fb as *mut u32, 320 * 200);
            }
       // }


         //   scale_nearest_bytes(buf, 320, 200, slice, res.0, res.1, 4);

            boot::stall(Duration::from_millis(560));
    
//            core::ptr::copy(buf, fb_ptr, 320 * 200 * 4);
        }
    }
}

pub fn scale_nearest_bytes(
    src: &[u8], src_w: usize, src_h: usize, 
    dst: &mut [u8], dst_w: usize, dst_h: usize,
    bpp: usize
) {
    for y in 0..dst_h {
        for x in 0..dst_w {
            let src_x = x * src_w / dst_w;
            let src_y = y * src_h / dst_h;

            let src_idx = (src_y * src_w + src_x) * bpp;
            let dst_idx = (y * dst_w + x) * bpp;

            for i in 0..bpp {
                dst[dst_idx + i] = src[src_idx + i];
            }
        }
    }
}


