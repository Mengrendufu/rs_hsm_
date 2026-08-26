//============================================================================
// Host stand-in for the board support package (C BSP / SM_onAssert).
//
// Firmware replaces BSP_write / BSP_onAssert with UART/RTT/LED and
// uses #[panic_handler] instead of BSP_installPanicHandler.
//============================================================================
#![allow(non_snake_case, dead_code)]

/// Console output. Swap for a UART write on the MCU.
pub fn BSP_write(msg: &str) {
    print!("{}", msg);
}

/// Unrecoverable assert sink. Same role as C `SM_onAssert`.
pub fn BSP_onAssert(info: &impl core::fmt::Display) {
    eprintln!("BSP_onAssert: {info}");
}

/// Host: install once at startup, before HSM init/dispatch.
///
/// Firmware:
/// ```ignore
/// #[panic_handler]
/// fn panic(info: &core::panic::PanicInfo) -> ! {
///     BSP_onAssert(info);
///     loop {}
/// }
/// ```
pub fn BSP_installPanicHandler() {
    std::panic::set_hook(Box::new(|info| {
        BSP_onAssert(info);
    }));
}
