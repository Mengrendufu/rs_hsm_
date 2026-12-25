mod bsp;
mod smhsmtst;

use smhsmtst::{EXPECTED, SEQUENCE, SmHsmTst};

fn main() {
    bsp::install_panic_handler();

    let mut app = SmHsmTst::new();
    for &sig in SEQUENCE {
        app.print("\n");
        app.dispatch(&sig);
    }
    app.print("\n");
    assert_eq!(app.into_trace(), EXPECTED);
}
