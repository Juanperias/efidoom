use core::sync::atomic::AtomicUsize;

pub static DOOM_WAD: &[u8] = include_bytes!("../../doom.wad");

pub static WAD_OFFSET: AtomicUsize = AtomicUsize::new(0);
