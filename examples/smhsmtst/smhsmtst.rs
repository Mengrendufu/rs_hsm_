//============================================================================
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]
use rs_hsm_::{
    Hsm, HsmStateRet, HsmTrait, SM_HSM_TOP, SM_State, StateRef, child_state,
};
use super::bsp;

// Event & Signals ===========================================================
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    A_SIG { payload: () },
    B_SIG { payload: () },
    C_SIG { payload: () },
    D_SIG { payload: () },
    E_SIG { payload: () },
    F_SIG { payload: () },
    G_SIG { payload: () },
    H_SIG { payload: () },
    I_SIG { payload: () },
    J_SIG { payload: () },
    K_SIG { payload: () },
    L_SIG { payload: () },
    M_SIG { payload: () },
    N_SIG { payload: () },
    O_SIG { payload: () },
    P_SIG { payload: () },
}

pub const SEQUENCE: &[Signal] = &[
    Signal::A_SIG { payload: () },
    Signal::B_SIG { payload: () },
    Signal::C_SIG { payload: () },
    Signal::D_SIG { payload: () },
    Signal::E_SIG { payload: () },
    Signal::E_SIG { payload: () },
    Signal::F_SIG { payload: () },
    Signal::G_SIG { payload: () },
    Signal::H_SIG { payload: () },
    Signal::I_SIG { payload: () },
    Signal::J_SIG { payload: () },
    Signal::K_SIG { payload: () },
    Signal::L_SIG { payload: () },
    Signal::I_SIG { payload: () },
    Signal::M_SIG { payload: () },
    Signal::N_SIG { payload: () },
    Signal::O_SIG { payload: () },
    Signal::P_SIG { payload: () },
    Signal::N_SIG { payload: () },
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

// SmHsmTstCtx declaration ===================================================
// vvvvvvvvvvvvvvvvvvvv $declare_class${AOs::SmHsmTstCtx} vvvvvvvvvvvvvvvvvvvv
struct SmHsmTstCtx {
    foo: bool,
    trace: String,
    hist_s2: Option<StateRef<SmHsmTstCtx>>,
    hist_s22: Option<StateRef<SmHsmTstCtx>>,
}
// ^^^^^^^^^^^^^^^^^^^^ $declare_class${AOs::SmHsmTstCtx} ^^^^^^^^^^^^^^^^^^^^

// SmHsmTst declaration ======================================================
// vvvvvvvvvvvvvvvvvvvvvvvv $declare${AOs::SmHsmTst} vvvvvvvvvvvvvvvvvvvvvvvvv
pub struct SmHsmTst {
    hsm: Hsm<SmHsmTstCtx>,
    ctx: SmHsmTstCtx,
}
// ^^^^^^^^^^^^^^^^^^^^^^^^ $declare${AOs::SmHsmTst} ^^^^^^^^^^^^^^^^^^^^^^^^^

// SmHsmTst implementation ===================================================
// vvvvvvvvvvvvvvvvvvvvvv $define_class${AOs::SmHsmTst} vvvvvvvvvvvvvvvvvvvvvv
impl SmHsmTst {
    pub fn new() -> Self {
        let mut ao_ctx = SmHsmTstCtx {
            foo: false,
            trace: String::new(),
            hist_s2: None,
            hist_s22: None,
        };
        let hsm = Hsm::<SmHsmTstCtx>::init(&mut ao_ctx);
        Self { hsm, ctx: ao_ctx }
    }
    pub fn dispatch(&mut self, event: &Signal) {
        self.hsm.dispatch(&mut self.ctx, event);
    }
    pub fn print(&mut self, msg: &str) {
        record(&mut self.ctx, msg);
    }
    pub fn into_trace(&mut self) -> String {
        self.ctx.trace.clone()
    }
}
// ^^^^^^^^^^^^^^^^^^^^^^ $define_class${AOs::SmHsmTst} ^^^^^^^^^^^^^^^^^^^^^^

// HSM implementation ========================================================
// vvvvvvvvvvvvvvvvvvvvvv $define_sm${AOs::SmHsmTstCtx} vvvvvvvvvvvvvvvvvvvvvv
impl HsmTrait for SmHsmTstCtx {
    type Event = Signal;

    fn top_initial(me: &mut Self) -> StateRef<Self> {
        me.foo = false;
        record(me, "top-INIT::");
        me.hist_s2 = Some(&SmHsmTstCtx_s21);
        me.hist_s22 = Some(&SmHsmTstCtx_s221);
        &SmHsmTstCtx_s1
    }
}

static SmHsmTstCtx_s1: SM_State<SmHsmTstCtx> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(SmHsmTstCtx_s1_init_),
    entry: Some(SmHsmTstCtx_s1_entry_),
    exit: Some(SmHsmTstCtx_s1_exit_),
    handler: SmHsmTstCtx_s1_,
};

static SmHsmTstCtx_s11: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTstCtx_s1),
    init: None,
    entry: Some(SmHsmTstCtx_s11_entry_),
    exit: Some(SmHsmTstCtx_s11_exit_),
    handler: SmHsmTstCtx_s11_,
};

static SmHsmTstCtx_s12: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTstCtx_s1),
    init: None,
    entry: Some(SmHsmTstCtx_s12_entry_),
    exit: Some(SmHsmTstCtx_s12_exit_),
    handler: SmHsmTstCtx_s12_,
};

static SmHsmTstCtx_s2: SM_State<SmHsmTstCtx> = SM_State {
    parent: SM_HSM_TOP,
    init: Some(SmHsmTstCtx_s2_init_),
    entry: Some(SmHsmTstCtx_s2_entry_),
    exit: Some(SmHsmTstCtx_s2_exit_),
    handler: SmHsmTstCtx_s2_,
};

static SmHsmTstCtx_s21: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTstCtx_s2),
    init: None,
    entry: Some(SmHsmTstCtx_s21_entry_),
    exit: Some(SmHsmTstCtx_s21_exit_),
    handler: SmHsmTstCtx_s21_,
};

static SmHsmTstCtx_s22: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTstCtx_s2),
    init: Some(SmHsmTstCtx_s22_init_),
    entry: Some(SmHsmTstCtx_s22_entry_),
    exit: Some(SmHsmTstCtx_s22_exit_),
    handler: SmHsmTstCtx_s22_,
};

static SmHsmTstCtx_s221: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTstCtx_s22),
    init: None,
    entry: Some(SmHsmTstCtx_s221_entry_),
    exit: Some(SmHsmTstCtx_s221_exit_),
    handler: SmHsmTstCtx_s221_,
};

static SmHsmTstCtx_s222: SM_State<SmHsmTstCtx> = SM_State {
    parent: Some(&SmHsmTstCtx_s22),
    init: None,
    entry: Some(SmHsmTstCtx_s222_entry_),
    exit: Some(SmHsmTstCtx_s222_exit_),
    handler: SmHsmTstCtx_s222_,
};

fn SmHsmTstCtx_s1_init_(me: &mut SmHsmTstCtx) -> StateRef<SmHsmTstCtx> {
    record(me, "s1-INIT.");
    &SmHsmTstCtx_s11
}

fn SmHsmTstCtx_s1_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s1-ENTRY.");
}

fn SmHsmTstCtx_s1_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s1-EXIT.");
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s1_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::A_SIG { payload } => {
            record(me, "s1-A    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s2)
        }
        Signal::N_SIG { payload } => {
            record(me, "s1-N    ::");
            HsmStateRet::SM_HISTORY(me.hist_s22.unwrap())
        }
        Signal::L_SIG { payload } => {
            record(me, "s1-L    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s12)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s11_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s11-ENTRY.");
}

fn SmHsmTstCtx_s11_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s11-EXIT.");
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s11_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::H_SIG { payload } => {
            record(me, "s11-H   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s12)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s12_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s12-ENTRY.");
}

fn SmHsmTstCtx_s12_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s12-EXIT.");
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s12_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::I_SIG { payload } => {
            record(me, "s12-I   ::");
            HsmStateRet::SM_HISTORY(me.hist_s2.unwrap())
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s2_init_(me: &mut SmHsmTstCtx) -> StateRef<SmHsmTstCtx> {
    record(me, "s2-INIT.");
    &SmHsmTstCtx_s221
}

fn SmHsmTstCtx_s2_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s2-ENTRY.");
}

fn SmHsmTstCtx_s2_exit_(me: &mut SmHsmTstCtx, curr: StateRef<SmHsmTstCtx>) {
    record(me, "s2-EXIT.");
    me.hist_s2 = Some(child_state(curr, &SmHsmTstCtx_s2));
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s2_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::F_SIG { payload } => {
            record(me, "s2-F    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s21)
        }
        Signal::G_SIG { payload } => {
            record(me, "s2-G    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s1)
        }
        Signal::K_SIG { payload } => {
            record(me, "s2-K    ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s1)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s21_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s21-ENTRY.");
}

fn SmHsmTstCtx_s21_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s21-EXIT.");
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s21_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::J_SIG { payload } => {
            record(me, "s21-J   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s22)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s22_init_(me: &mut SmHsmTstCtx) -> StateRef<SmHsmTstCtx> {
    record(me, "s22-INIT.");
    &SmHsmTstCtx_s221
}

fn SmHsmTstCtx_s22_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s22-ENTRY.");
}

fn SmHsmTstCtx_s22_exit_(me: &mut SmHsmTstCtx, curr: StateRef<SmHsmTstCtx>) {
    record(me, "s22-EXIT.");
    me.hist_s22 = Some(curr);
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s22_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::E_SIG { payload } => {
            if !me.foo {
                me.foo = true;
                record(me, "s22-E   ::");
                return HsmStateRet::SM_HANDLED;
            }
            return HsmStateRet::SM_SUPER;
        }
        Signal::M_SIG { payload } => {
            record(me, "s22-M   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s1)
        }
        Signal::O_SIG { payload } => {
            record(me, "s22-O   ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s222)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s221_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s221-ENTRY.");
}

fn SmHsmTstCtx_s221_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s221-EXIT.");
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s221_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::B_SIG { payload } => {
            record(me, "s221-B  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s221)
        }
        Signal::C_SIG { payload } => {
            record(me, "s221-C  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s22)
        }
        Signal::D_SIG { payload } => {
            record(me, "s221-D  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s2)
        }
        Signal::E_SIG { payload } => {
            if me.foo {
                me.foo = false;
                record(me, "s221-E  ::");
                return HsmStateRet::SM_HANDLED;
            }
            return HsmStateRet::SM_SUPER;
        }
        Signal::J_SIG { payload } => {
            record(me, "s221-J  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s21)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}

fn SmHsmTstCtx_s222_entry_(me: &mut SmHsmTstCtx) {
    record(me, "s222-ENTRY.");
}

fn SmHsmTstCtx_s222_exit_(me: &mut SmHsmTstCtx, _curr: StateRef<SmHsmTstCtx>) {
    record(me, "s222-EXIT.");
}

#[allow(unused_variables)]
fn SmHsmTstCtx_s222_(me: &mut SmHsmTstCtx, event: &Signal) -> HsmStateRet<SmHsmTstCtx> {
    match event {
        Signal::P_SIG { payload } => {
            record(me, "s222-P  ::");
            HsmStateRet::SM_TRANSITION(&SmHsmTstCtx_s1)
        }
        _ => HsmStateRet::SM_SUPER,
    }
}
// ^^^^^^^^^^^^^^^^^^^^^^ $define_sm${AOs::SmHsmTstCtx} ^^^^^^^^^^^^^^^^^^^^^^

// Orchestration =============================================================
fn record(me: &mut SmHsmTstCtx, msg: &str) {
    me.trace.push_str(msg);
    bsp::write(msg);
}