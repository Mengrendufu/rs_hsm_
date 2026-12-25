#[path = "../examples/smhsmtst/bsp.rs"]
mod bsp;
#[path = "../examples/smhsmtst/smhsmtst.rs"]
mod smhsmtst;

use smhsmtst::{EXPECTED, SEQUENCE, SmHsmTst};

#[test]
fn smhsmtst_sequence_matches_reference() {
    let mut app = SmHsmTst::new();
    for &sig in SEQUENCE {
        app.print("\n");
        app.dispatch(&sig);
    }
    app.print("\n");
    assert_eq!(app.into_trace(), EXPECTED);
}
