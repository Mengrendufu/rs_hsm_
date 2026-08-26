mod model;

use model::{EXPECTED, SEQUENCE, SmHsmTst};

fn main() {
    let mut app = SmHsmTst::new();
    app.init();
    for &sig in SEQUENCE {
        app.print("\n");
        app.dispatch(&sig);
    }
    app.print("\n");
    assert_eq!(app.intoTrace(), EXPECTED);
}
