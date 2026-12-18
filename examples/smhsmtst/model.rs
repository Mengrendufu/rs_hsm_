#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]

use rs_hsm_::{
    Hsm, HsmStateRet, HsmTrait, SM_HSM_TOP, SM_State, StateRef, child_state,
};

use super::bsp;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    A_SIG,
    B_SIG,
    C_SIG,
    D_SIG,
    E_SIG,
    F_SIG,
    G_SIG,
    H_SIG,
    I_SIG,
    J_SIG,
    K_SIG,
    L_SIG,
    M_SIG,
    N_SIG,
    O_SIG,
    P_SIG,
}

pub const SEQUENCE: &[Signal] = &[
    Signal::A_SIG,
    Signal::B_SIG,
    Signal::C_SIG,
    Signal::D_SIG,
    Signal::E_SIG,
    Signal::E_SIG,
    Signal::F_SIG,
    Signal::G_SIG,
    Signal::H_SIG,
    Signal::I_SIG,
    Signal::J_SIG,
    Signal::K_SIG,
    Signal::L_SIG,
    Signal::I_SIG,
    Signal::M_SIG,
    Signal::N_SIG,
    Signal::O_SIG,
    Signal::P_SIG,
    Signal::N_SIG,
];

pub const EXPECTED: &str = concat!(
    "top-INIT::s1-ENTRY.s1-INIT.s11-ENTRY.\n",
    "s1-A    ::s11-EXIT.s1-EXIT.s2-ENTRY.s2-INIT.s22-ENTRY.s221-ENTRY.\n",
    "s221-B  ::s221-EXIT.s221-ENTRY.\n",
    "s221-C  ::s221-EXIT.s22-INIT.s221-ENTRY.\n",
    "s221-D  ::s221-EXIT.s22-EXIT.s2-INIT.s22-ENTRY.s221-ENTRY.\n",
    "s22-E   ::\n",
    "s221-E  ::\n",
    "s2-F    ::s221-EXIT.s22-EXIT.s21-ENTRY.\n",
    "s2-G    ::s21-EXIT.s2-EXIT.s1-ENTRY.s1-INIT.s11-ENTRY.\n",
    "s11-H   ::s11-EXIT.s12-ENTRY.\n",
    "s12-I   ::s12-EXIT.s1-EXIT.s2-ENTRY.s21-ENTRY.\n",
    "s21-J   ::s21-EXIT.s22-ENTRY.s22-INIT.s221-ENTRY.\n",
    "s2-K    ::s221-EXIT.s22-EXIT.s2-EXIT.s1-ENTRY.s1-INIT.s11-ENTRY.\n",
    "s1-L    ::s11-EXIT.s12-ENTRY.\n",
    "s12-I   ::s12-EXIT.s1-EXIT.s2-ENTRY.s22-ENTRY.s22-INIT.s221-ENTRY.\n",
    "s22-M   ::s221-EXIT.s22-EXIT.s2-EXIT.s1-ENTRY.s1-INIT.s11-ENTRY.\n",
    "s1-N    ::s11-EXIT.s1-EXIT.s2-ENTRY.s22-ENTRY.s221-ENTRY.\n",
    "s22-O   ::s221-EXIT.s222-ENTRY.\n",
    "s222-P  ::s222-EXIT.s22-EXIT.s2-EXIT.s1-ENTRY.s1-INIT.s11-ENTRY.\n",
    "s1-N    ::s11-EXIT.s1-EXIT.s2-ENTRY.s22-ENTRY.s222-ENTRY.\n",
);

pub struct SmHsmTstCtx {
    foo: bool,
    hist_s2: Option<StateRef<SmHsmTstCtx>>,
    hist_s22: Option<StateRef<SmHsmTstCtx>>,
    trace: String,
}

pub struct SmHsmTst {
    hsm: Hsm<SmHsmTstCtx>,
    ao_ctx: SmHsmTstCtx,
}

impl HsmTrait for SmHsmTstCtx {
    type Event = Signal;

    fn top_initial(me: &mut Self) -> StateRef<Self> {
        me.foo = false;
        record(me, "top-INIT::");
        me.hist_s2 = Some(&SmHsmTst_s21);
        me.hist_s22 = Some(&SmHsmTst_s221);
        &SmHsmTst_s1
    }
}

impl SmHsmTst {
    pub fn new() -> Self {
        let mut ao_ctx = SmHsmTstCtx {
            foo: false,
            hist_s2: None,
            hist_s22: None,
            trace: String::new(),
        };
        let hsm = Hsm::<SmHsmTstCtx>::init(&mut ao_ctx);
        Self { hsm, ao_ctx }
    }

    pub fn dispatch(&mut self, event: &Signal) {
        self.hsm.dispatch(&mut self.ao_ctx, event);
    }

    pub fn print(&mut self, msg: &str) {
        record(&mut self.ao_ctx, msg);
    }

    pub fn into_trace(self) -> String {
        self.ao_ctx.trace
    }
}

fn record(me: &mut SmHsmTstCtx, msg: &str) {
    me.trace.push_str(msg);
    bsp::write(msg);
}

static SmHsmTst_s1: SM_State<SmHsmTstCtx> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(SmHsmTst_s1_init_),
    entry: Some(SmHsmTst_s1_entry_),
    exit: Some(SmHsmTst_s1_exit_),
    handler: SmHsmTst_s1_,
};

static SmHsmTst_s11: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTst_s1),
    init: None,
    entry: Some(SmHsmTst_s11_entry_),
    exit: Some(SmHsmTst_s11_exit_),
    handler: SmHsmTst_s11_,
};

static SmHsmTst_s12: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTst_s1),
    init: None,
    entry: Some(SmHsmTst_s12_entry_),
    exit: Some(SmHsmTst_s12_exit_),
    handler: SmHsmTst_s12_,
};

static SmHsmTst_s2: SM_State<SmHsmTstCtx> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(SmHsmTst_s2_init_),
    entry: Some(SmHsmTst_s2_entry_),
    exit: Some(SmHsmTst_s2_exit_),
    handler: SmHsmTst_s2_,
};

static SmHsmTst_s21: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTst_s2),
    init: None,
    entry: Some(SmHsmTst_s21_entry_),
    exit: Some(SmHsmTst_s21_exit_),
    handler: SmHsmTst_s21_,
};

static SmHsmTst_s22: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTst_s2),
    init: Some(SmHsmTst_s22_init_),
    entry: Some(SmHsmTst_s22_entry_),
    exit: Some(SmHsmTst_s22_exit_),
    handler: SmHsmTst_s22_,
};

static SmHsmTst_s221: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTst_s22),
    init: None,
    entry: Some(SmHsmTst_s221_entry_),
    exit: Some(SmHsmTst_s221_exit_),
    handler: SmHsmTst_s221_,
};

static SmHsmTst_s222: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTst_s22),
    init: None,
    entry: Some(SmHsmTst_s222_entry_),
    exit: Some(SmHsmTst_s222_exit_),
    handler: SmHsmTst_s222_,
};

fn SmHsmTst_s1_init_(me: &mut SmHsmTstCtx) -> StateRef<SmHsmTstCtx> {
    record(me, "s1-INIT.");
    &SmHsmTst_s11
}

fn SmHsmTst_s1_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s1-ENTRY.");
}

fn SmHsmTst_s1_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s1-EXIT.");
}

fn SmHsmTst_s1_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::A_SIG => {
            record(me, "s1-A    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s2)
        }
        Signal::N_SIG => {
            record(me, "s1-N    ::");
            HsmStateRet::SM_HISTORY(me.hist_s22.unwrap())
        }
        Signal::L_SIG => {
            record(me, "s1-L    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s12)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s11_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s11-ENTRY.");
}

fn SmHsmTst_s11_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s11-EXIT.");
}

fn SmHsmTst_s11_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::H_SIG => {
            record(me, "s11-H   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s12)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s12_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s12-ENTRY.");
}

fn SmHsmTst_s12_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s12-EXIT.");
}

fn SmHsmTst_s12_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::I_SIG => {
            record(me, "s12-I   ::");
            HsmStateRet::SM_HISTORY(me.hist_s2.unwrap())
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s2_init_(me: &mut SmHsmTstCtx) -> StateRef<SmHsmTstCtx> {
    record(me, "s2-INIT.");
    &SmHsmTst_s221
}

fn SmHsmTst_s2_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s2-ENTRY.");
}

fn SmHsmTst_s2_exit_(me: &mut SmHsmTstCtx, curr: StateRef<SmHsmTstCtx>) {
    record(me, "s2-EXIT.");
    me.hist_s2 = Some(child_state(curr, &SmHsmTst_s2));
}

fn SmHsmTst_s2_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::F_SIG => {
            record(me, "s2-F    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s21)
        }
        Signal::G_SIG => {
            record(me, "s2-G    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s1)
        }
        Signal::K_SIG => {
            record(me, "s2-K    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s1)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s21_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s21-ENTRY.");
}

fn SmHsmTst_s21_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s21-EXIT.");
}

fn SmHsmTst_s21_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::J_SIG => {
            record(me, "s21-J   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s22)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s22_init_(me: &mut SmHsmTstCtx) -> StateRef<SmHsmTstCtx> {
    record(me, "s22-INIT.");
    &SmHsmTst_s221
}

fn SmHsmTst_s22_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s22-ENTRY.");
}

fn SmHsmTst_s22_exit_(me: &mut SmHsmTstCtx, curr: StateRef<SmHsmTstCtx>) {
    record(me, "s22-EXIT.");
    me.hist_s22 = Some(curr);
}

fn SmHsmTst_s22_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::E_SIG => {
            if !me.foo {
                me.foo = true;
                record(me, "s22-E   ::");
                return HsmStateRet::SM_HANDLED;
            }
            HsmStateRet::SM_SUPER
        }
        Signal::M_SIG => {
            record(me, "s22-M   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s1)
        }
        Signal::O_SIG => {
            record(me, "s22-O   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s222)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s221_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s221-ENTRY.");
}

fn SmHsmTst_s221_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s221-EXIT.");
}

fn SmHsmTst_s221_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::B_SIG => {
            record(me, "s221-B  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s221)
        }
        Signal::C_SIG => {
            record(me, "s221-C  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s22)
        }
        Signal::D_SIG => {
            record(me, "s221-D  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s2)
        }
        Signal::E_SIG => {
            if me.foo {
                me.foo = false;
                record(me, "s221-E  ::");
                return HsmStateRet::SM_HANDLED;
            }
            HsmStateRet::SM_SUPER
        }
        Signal::J_SIG => {
            record(me, "s221-J  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s21)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTst_s222_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s222-ENTRY.");
}

fn SmHsmTst_s222_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s222-EXIT.");
}

fn SmHsmTst_s222_(
    me: &mut SmHsmTstCtx,
    event: &Signal,
) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::P_SIG => {
            record(me, "s222-P  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTst_s1)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}
