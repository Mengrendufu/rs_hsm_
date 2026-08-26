#![allow(non_snake_case)]

#[path = "../examples/smhsmtst/bsp.rs"]
mod bsp;
#[path = "../examples/smhsmtst/model.rs"]
mod model;

use model::{EXPECTED, SEQUENCE, SmHsmTst};

#[test]
fn smhsmtstSequenceMatchesCReference() {
    let mut app = SmHsmTst::new();
    app.init();
    for &sig in SEQUENCE {
        app.print("\n");
        app.dispatch(&sig);
    }
    app.print("\n");
    assert_eq!(app.intoTrace(), EXPECTED);
}
