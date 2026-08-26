//============================================================================
// Copyright (C) 2026 Sunny Matato
//
// Port of sm_hsm/test/src/smhsmtst.c onto rs_hsm_.
//============================================================================
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use rs_hsm_::{SM_Hsm, SM_HsmState, SM_HsmTrait, SM_RetState, SM_StatePtr};

//============================================================================
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SmHsmTstSig {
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

pub struct SmHsmTstData {
    foo: bool,
    histS2: Option<SM_StatePtr<SmHsmTstData>>,
    histS22: Option<SM_StatePtr<SmHsmTstData>>,
    trace: String,
}

fn BSP_print(me: &mut SmHsmTstData, msg: &str) {
    me.trace.push_str(msg);
    print!("{}", msg);
}

//============================================================================
fn SmHsmTst_s1_init_(me: &mut SmHsmTstData) -> SM_StatePtr<SmHsmTstData> {
    BSP_print(me, "s1-INIT.");
    &SmHsmTst_s11
}

fn SmHsmTst_s1_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s1-ENTRY.");
}

fn SmHsmTst_s1_exit_(
    me: &mut SmHsmTstData,
    _curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s1-EXIT.");
}

fn SmHsmTst_s1_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::A_SIG => {
            BSP_print(me, "s1-A    ::");
            SM_RetState::TRAN(&SmHsmTst_s2)
        }
        SmHsmTstSig::N_SIG => {
            BSP_print(me, "s1-N    ::");
            SM_RetState::HIST(me.histS22.unwrap())
        }
        SmHsmTstSig::L_SIG => {
            BSP_print(me, "s1-L    ::");
            SM_RetState::TRAN(&SmHsmTst_s12)
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s11_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s11-ENTRY.");
}

fn SmHsmTst_s11_exit_(
    me: &mut SmHsmTstData,
    _curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s11-EXIT.");
}

fn SmHsmTst_s11_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::H_SIG => {
            BSP_print(me, "s11-H   ::");
            SM_RetState::TRAN(&SmHsmTst_s12)
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s12_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s12-ENTRY.");
}

fn SmHsmTst_s12_exit_(
    me: &mut SmHsmTstData,
    _curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s12-EXIT.");
}

fn SmHsmTst_s12_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::I_SIG => {
            BSP_print(me, "s12-I   ::");
            SM_RetState::HIST(me.histS2.unwrap())
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s2_init_(me: &mut SmHsmTstData) -> SM_StatePtr<SmHsmTstData> {
    BSP_print(me, "s2-INIT.");
    &SmHsmTst_s221
}

fn SmHsmTst_s2_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s2-ENTRY.");
}

fn SmHsmTst_s2_exit_(me: &mut SmHsmTstData, curr: SM_StatePtr<SmHsmTstData>) {
    BSP_print(me, "s2-EXIT.");
    me.histS2 = Some(SM_Hsm::childState(curr, &SmHsmTst_s2));
}

fn SmHsmTst_s2_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::F_SIG => {
            BSP_print(me, "s2-F    ::");
            SM_RetState::TRAN(&SmHsmTst_s21)
        }
        SmHsmTstSig::G_SIG | SmHsmTstSig::K_SIG => {
            if *e == SmHsmTstSig::G_SIG {
                BSP_print(me, "s2-G    ::");
            } else {
                BSP_print(me, "s2-K    ::");
            }
            SM_RetState::TRAN(&SmHsmTst_s1)
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s21_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s21-ENTRY.");
}

fn SmHsmTst_s21_exit_(
    me: &mut SmHsmTstData,
    _curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s21-EXIT.");
}

fn SmHsmTst_s21_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::J_SIG => {
            BSP_print(me, "s21-J   ::");
            SM_RetState::TRAN(&SmHsmTst_s22)
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s22_init_(me: &mut SmHsmTstData) -> SM_StatePtr<SmHsmTstData> {
    BSP_print(me, "s22-INIT.");
    &SmHsmTst_s221
}

fn SmHsmTst_s22_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s22-ENTRY.");
}

fn SmHsmTst_s22_exit_(
    me: &mut SmHsmTstData,
    curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s22-EXIT.");
    me.histS22 = Some(curr);
}

fn SmHsmTst_s22_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::E_SIG => {
            if !me.foo {
                me.foo = true;
                BSP_print(me, "s22-E   ::");
                SM_RetState::HANDLED
            } else {
                SM_RetState::SUPER
            }
        }
        SmHsmTstSig::M_SIG => {
            BSP_print(me, "s22-M   ::");
            SM_RetState::TRAN(&SmHsmTst_s1)
        }
        SmHsmTstSig::O_SIG => {
            BSP_print(me, "s22-O   ::");
            SM_RetState::TRAN(&SmHsmTst_s222)
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s221_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s221-ENTRY.");
}

fn SmHsmTst_s221_exit_(
    me: &mut SmHsmTstData,
    _curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s221-EXIT.");
}

fn SmHsmTst_s221_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::B_SIG => {
            BSP_print(me, "s221-B  ::");
            SM_RetState::TRAN(&SmHsmTst_s221)
        }
        SmHsmTstSig::C_SIG => {
            BSP_print(me, "s221-C  ::");
            SM_RetState::TRAN(&SmHsmTst_s22)
        }
        SmHsmTstSig::D_SIG => {
            BSP_print(me, "s221-D  ::");
            SM_RetState::TRAN(&SmHsmTst_s2)
        }
        SmHsmTstSig::E_SIG => {
            if me.foo {
                me.foo = false;
                BSP_print(me, "s221-E  ::");
                SM_RetState::HANDLED
            } else {
                SM_RetState::SUPER
            }
        }
        SmHsmTstSig::J_SIG => {
            BSP_print(me, "s221-J  ::");
            SM_RetState::TRAN(&SmHsmTst_s21)
        }
        _ => SM_RetState::SUPER,
    }
}

fn SmHsmTst_s222_entry_(me: &mut SmHsmTstData) {
    BSP_print(me, "s222-ENTRY.");
}

fn SmHsmTst_s222_exit_(
    me: &mut SmHsmTstData,
    _curr: SM_StatePtr<SmHsmTstData>,
) {
    BSP_print(me, "s222-EXIT.");
}

fn SmHsmTst_s222_(
    me: &mut SmHsmTstData,
    e: &SmHsmTstSig,
) -> SM_RetState<SmHsmTstData> {
    match e {
        SmHsmTstSig::P_SIG => {
            BSP_print(me, "s222-P  ::");
            SM_RetState::TRAN(&SmHsmTst_s1)
        }
        _ => SM_RetState::SUPER,
    }
}

static SmHsmTst_s1: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: None,
    init_: Some(SmHsmTst_s1_init_),
    entry_: Some(SmHsmTst_s1_entry_),
    exit_: Some(SmHsmTst_s1_exit_),
    handler_: SmHsmTst_s1_,
};

static SmHsmTst_s11: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: Some(&SmHsmTst_s1),
    init_: None,
    entry_: Some(SmHsmTst_s11_entry_),
    exit_: Some(SmHsmTst_s11_exit_),
    handler_: SmHsmTst_s11_,
};

static SmHsmTst_s12: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: Some(&SmHsmTst_s1),
    init_: None,
    entry_: Some(SmHsmTst_s12_entry_),
    exit_: Some(SmHsmTst_s12_exit_),
    handler_: SmHsmTst_s12_,
};

static SmHsmTst_s2: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: None,
    init_: Some(SmHsmTst_s2_init_),
    entry_: Some(SmHsmTst_s2_entry_),
    exit_: Some(SmHsmTst_s2_exit_),
    handler_: SmHsmTst_s2_,
};

static SmHsmTst_s21: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: Some(&SmHsmTst_s2),
    init_: None,
    entry_: Some(SmHsmTst_s21_entry_),
    exit_: Some(SmHsmTst_s21_exit_),
    handler_: SmHsmTst_s21_,
};

static SmHsmTst_s22: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: Some(&SmHsmTst_s2),
    init_: Some(SmHsmTst_s22_init_),
    entry_: Some(SmHsmTst_s22_entry_),
    exit_: Some(SmHsmTst_s22_exit_),
    handler_: SmHsmTst_s22_,
};

static SmHsmTst_s221: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: Some(&SmHsmTst_s22),
    init_: None,
    entry_: Some(SmHsmTst_s221_entry_),
    exit_: Some(SmHsmTst_s221_exit_),
    handler_: SmHsmTst_s221_,
};

static SmHsmTst_s222: SM_HsmState<SmHsmTstData> = SM_HsmState {
    super_: Some(&SmHsmTst_s22),
    init_: None,
    entry_: Some(SmHsmTst_s222_entry_),
    exit_: Some(SmHsmTst_s222_exit_),
    handler_: SmHsmTst_s222_,
};

impl SM_HsmTrait for SmHsmTstData {
    type Evt = SmHsmTstSig;

    fn topInitial(me: &mut Self) -> SM_StatePtr<Self> {
        me.foo = false;
        BSP_print(me, "top-INIT::");
        me.histS2 = Some(&SmHsmTst_s21);
        me.histS22 = Some(&SmHsmTst_s221);
        &SmHsmTst_s1
    }

    fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self) {
        hsm.init(me);
    }

    fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt) {
        hsm.dispatch(me, e);
    }
}

/// AO shell: engine and data sit side by side.
pub struct SmHsmTst {
    hsm: SM_Hsm<SmHsmTstData>,
    data: SmHsmTstData,
}

impl SmHsmTst {
    pub fn new() -> Self {
        Self {
            hsm: SM_Hsm::new(),
            data: SmHsmTstData {
                foo: false,
                histS2: None,
                histS22: None,
                trace: String::new(),
            },
        }
    }

    pub fn init(&mut self) {
        SmHsmTstData::init(&mut self.hsm, &mut self.data);
    }

    pub fn dispatch(&mut self, e: &SmHsmTstSig) {
        SmHsmTstData::dispatch(&mut self.hsm, &mut self.data, e);
    }

    pub fn print(&mut self, msg: &str) {
        BSP_print(&mut self.data, msg);
    }

    pub fn intoTrace(self) -> String {
        self.data.trace
    }
}

//============================================================================
pub const SEQUENCE: &[SmHsmTstSig] = &[
    SmHsmTstSig::A_SIG,
    SmHsmTstSig::B_SIG,
    SmHsmTstSig::C_SIG,
    SmHsmTstSig::D_SIG,
    SmHsmTstSig::E_SIG,
    SmHsmTstSig::E_SIG,
    SmHsmTstSig::F_SIG,
    SmHsmTstSig::G_SIG,
    SmHsmTstSig::H_SIG,
    SmHsmTstSig::I_SIG,
    SmHsmTstSig::J_SIG,
    SmHsmTstSig::K_SIG,
    SmHsmTstSig::L_SIG,
    SmHsmTstSig::I_SIG,
    SmHsmTstSig::M_SIG,
    SmHsmTstSig::N_SIG,
    SmHsmTstSig::O_SIG,
    SmHsmTstSig::P_SIG,
    SmHsmTstSig::N_SIG,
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
