use core::{fmt::Write, sync::atomic::{AtomicBool, Ordering}};




pub struct UartDriver(u16, AtomicBool);
impl UartDriver {
    pub const fn create(port: u16) -> UartDriver {
        UartDriver(port, AtomicBool::new(false))
    }

    pub fn port(&self) -> u16 {
        self.0
    }

    pub fn init(&self) {
        outb(self.0 + 1, 0); // disable all interrupts
        outb(self.0 + 3, 0x80); // enable dlab (baud rate divisor)
        outb(self.0, 0x03); // set divisor to 3 (lo byte)
        outb(self.0 + 1, 0); // hi byte
        outb(self.0 + 3, 0x03); // 8 bits no parity one stop bit 
        outb(self.0 + 2, 0xC7); // enable FIFO clear them 
        outb(self.0 + 4, 0x0B); // IRQ enables 
        outb(self.0 + 4, 0x1E); // lookback mode 

        outb(self.0, 0xAE);

        if inb(self.0) != 0xAE {
            panic!();
        }

        outb(self.0 + 4, 0x0f);

        self.1.store(true, core::sync::atomic::Ordering::SeqCst);
    }
   
    fn serial_received(&self) -> u8 {
        inb(self.0 + 5) & 1
    }

    pub fn read_serial(&self) -> u8 {
        while self.serial_received() == 0 {}

        inb(self.0)
    }

    fn is_empty(&self) -> u8 {
        inb(self.0 + 5) & 0x20
    }

    pub fn write_serial(&self, b: u8) {
        if !self.1.load(Ordering::SeqCst) {
            return;
        }

        while self.is_empty() == 0 {}

        outb(self.0, b);
    }
}


impl Write for UartDriver {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            self.write_char(c)?;
        }

        Ok(())
    }   
    fn write_char(&mut self, c: char) -> core::fmt::Result {
        self.write_serial(c as u8);

        Ok(())
    }
}




#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {{
        unsafe {
            let _ = writeln!(&mut DRIVER, $($arg)*);
            let _ = writeln!(&mut DRIVER, "\r\n");
        }
    }};
}


#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        unsafe {
            let _ = write!(&mut DRIVER, $($arg)*);
          //  let _ = writeln!(&mut DRIVER, "\r\n");
        }
    }};
}

fn outb(port: u16, val: u8) {
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("al") val,
            in("dx") port,

        );
    }
}

fn inb(port: u16) -> u8 {
    let mut result: u8 = 0;

    unsafe {
        core::arch::asm!(
            "in al, dx",
            out("al") result,
            in("dx") port,
        );
    }

    result
}
