use rs_hsm_::{
    Hsm, HsmStateRet, HsmTrait, SM_HSM_TOP, SM_State, StateRef, child_state,
};

struct Mini {
    log: u8,
}

impl HsmTrait for Mini {
    type Event = ();

    fn top_initial(_me: &mut Self) -> StateRef<Self> {
        &MINI_S
    }
}

fn mini_s_init(me: &mut Mini) -> StateRef<Mini> {
    me.log |= 0b0001;
    &MINI_CHILD
}

fn mini_s_entry(me: &mut Mini) {
    me.log |= 0b0010;
}

fn mini_s(_me: &mut Mini, _e: &()) -> HsmStateRet<Mini> {
    HsmStateRet::SM_SUPER
}

fn mini_child_entry(me: &mut Mini) {
    me.log |= 0b10000;
}

fn mini_child_exit(me: &mut Mini, _curr: StateRef<Mini>) {
    me.log |= 0b0100;
}

fn mini_child(me: &mut Mini, _e: &()) -> HsmStateRet<Mini> {
    me.log |= 0b1000;
    HsmStateRet::SM_TRANSITION(&MINI_S)
}

static MINI_S: SM_State<Mini> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(mini_s_init),
    entry: Some(mini_s_entry),
    exit: None,
    handler: mini_s,
};

static MINI_CHILD: SM_State<Mini> = SM_State {
    parent: Some(&MINI_S),
    init: None,
    entry: Some(mini_child_entry),
    exit: Some(mini_child_exit),
    handler: mini_child,
};

#[test]
fn actions_mutate_the_data() {
    let mut data = Mini { log: 0 };
    let mut hsm = Hsm::<Mini>::init(&mut data);
    assert_eq!(data.log, 0b0001 | 0b0010 | 0b10000);
    hsm.dispatch(&mut data, &());
    assert_eq!(data.log, 0b0001 | 0b0010 | 0b10000 | 0b1000 | 0b0100);
}

#[cfg(feature = "debug")]
#[test]
fn state_ret_debug_formats() {
    assert_eq!(
        format!("{:?}", HsmStateRet::<Mini>::SM_HANDLED),
        "SM_HANDLED"
    );
    assert_eq!(format!("{:?}", HsmStateRet::<Mini>::SM_SUPER), "SM_SUPER");
    assert!(
        format!("{:?}", HsmStateRet::<Mini>::SM_TRANSITION(&MINI_S))
            .starts_with("SM_TRANSITION(")
    );
    assert!(
        format!("{:?}", HsmStateRet::<Mini>::SM_HISTORY(&MINI_S))
            .starts_with("SM_HISTORY(")
    );
}

const AT_S: u8 = 1;
const AT_A: u8 = 2;
const AT_OUT: u8 = 4;

enum HistEvent {
    Leave,
    Restore,
}

struct HistData {
    hist_s: Option<StateRef<HistData>>,
    at: u8,
}

fn hist_s_init(_me: &mut HistData) -> StateRef<HistData> {
    &HIST_A
}

fn hist_s_entry(me: &mut HistData) {
    me.at = AT_S;
}

fn hist_s_exit(me: &mut HistData, curr: StateRef<HistData>) {
    me.hist_s = Some(child_state(curr, &HIST_S));
}

fn hist_s(_me: &mut HistData, e: &HistEvent) -> HsmStateRet<HistData> {
    match e {
        HistEvent::Leave => HsmStateRet::SM_TRANSITION(&HIST_OUT),
        HistEvent::Restore => HsmStateRet::SM_SUPER,
    }
}

fn hist_a_entry(me: &mut HistData) {
    me.at = AT_A;
}

fn hist_a(_me: &mut HistData, _e: &HistEvent) -> HsmStateRet<HistData> {
    HsmStateRet::SM_SUPER
}

fn hist_out_entry(me: &mut HistData) {
    me.at = AT_OUT;
}

fn hist_out(me: &mut HistData, e: &HistEvent) -> HsmStateRet<HistData> {
    match e {
        HistEvent::Restore => match me.hist_s {
            Some(state) => HsmStateRet::SM_HISTORY(state),
            None => HsmStateRet::SM_HANDLED,
        },
        _ => HsmStateRet::SM_SUPER,
    }
}

static HIST_S: SM_State<HistData> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(hist_s_init),
    entry: Some(hist_s_entry),
    exit: Some(hist_s_exit),
    handler: hist_s,
};

static HIST_A: SM_State<HistData> = SM_State {
    parent: Some(&HIST_S),
    init: None,
    entry: Some(hist_a_entry),
    exit: None,
    handler: hist_a,
};

static HIST_OUT: SM_State<HistData> = SM_State {
    parent: SM_HSM_TOP,
    init: None,
    entry: Some(hist_out_entry),
    exit: None,
    handler: hist_out,
};

impl HsmTrait for HistData {
    type Event = HistEvent;

    fn top_initial(me: &mut Self) -> StateRef<Self> {
        me.hist_s = Some(&HIST_A);
        &HIST_S
    }
}

#[test]
fn shallow_history_restores_direct_child() {
    let mut data = HistData {
        hist_s: None,
        at: 0,
    };
    let mut hsm = Hsm::<HistData>::init(&mut data);
    assert_eq!(data.at, AT_A);
    hsm.dispatch(&mut data, &HistEvent::Leave);
    assert_eq!(data.at, AT_OUT);
    assert!(core::ptr::eq(data.hist_s.unwrap(), &HIST_A));
    hsm.dispatch(&mut data, &HistEvent::Restore);
    assert_eq!(data.at, AT_A);
}

struct Data;

fn parent_init(_me: &mut Data) -> StateRef<Data> {
    &ORPHAN
}

fn handler(_me: &mut Data, _e: &()) -> HsmStateRet<Data> {
    HsmStateRet::SM_HANDLED
}

static PARENT: SM_State<Data> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(parent_init),
    entry: None,
    exit: None,
    handler,
};

static ORPHAN: SM_State<Data> = SM_State {
    parent: SM_HSM_TOP,
    init: None,
    entry: None,
    exit: None,
    handler,
};

impl HsmTrait for Data {
    type Event = ();

    fn top_initial(_me: &mut Self) -> StateRef<Self> {
        &PARENT
    }
}

#[test]
#[should_panic(expected = "init target is not a descendant")]
fn init_target_must_be_descendant() {
    let mut data = Data;
    let _ = Hsm::<Data>::init(&mut data);
}

struct DepthData;

fn depth_handler(_me: &mut DepthData, _e: &()) -> HsmStateRet<DepthData> {
    HsmStateRet::SM_HANDLED
}

static DEPTH_3: SM_State<DepthData> = SM_State {
    parent: Some(&DEPTH_2),
    init: None,
    entry: None,
    exit: None,
    handler: depth_handler,
};

static DEPTH_2: SM_State<DepthData> = SM_State {
    parent: Some(&DEPTH_1),
    init: None,
    entry: None,
    exit: None,
    handler: depth_handler,
};

static DEPTH_1: SM_State<DepthData> = SM_State {
    parent: SM_HSM_TOP,
    init: None,
    entry: None,
    exit: None,
    handler: depth_handler,
};

impl HsmTrait for DepthData {
    type Event = ();

    fn top_initial(_me: &mut Self) -> StateRef<Self> {
        &DEPTH_3
    }
}

#[test]
#[should_panic(expected = "state nesting exceeds DEPTH")]
fn depth_limit_is_enforced() {
    let mut data = DepthData;
    let _ = Hsm::<DepthData, 2>::init(&mut data);
}
