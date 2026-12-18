#![allow(dead_code)]

pub fn write(msg: &str) {
    print!("{}", msg);
}

pub fn on_assert(info: &impl core::fmt::Display) {
    eprintln!("BSP_onAssert: {info}");
}

pub fn install_panic_handler() {
    std::panic::set_hook(Box::new(|info| {
        on_assert(info);
    }));
}
