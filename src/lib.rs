//============================================================================
// Copyright (C) 2026 Sunny Matato
//
// This program is free software. It comes without any warranty, to
// the extent permitted by applicable law. You can redistribute it
// and/or modify it under the terms of the Do What The Fuck You Want
// To Public License, Version 2, as published by Sam Hocevar.
// See http://www.wtfpl.net/ for more details.
//============================================================================
#![no_std]
#![allow(non_camel_case_types, non_snake_case)]

use core::ptr;

//============================================================================
// Trait contract (implemented by handler data, not by the engine)
//============================================================================

const SM_MAX_NEST_DEPTH_: usize = 5;

/// Implemented by the data object that state actions mutate.
///
/// Compose `SM_Hsm<Self>` *beside* this type. Do not embed the
/// engine in `Self`. `init` / `dispatch` are the AO wrappers:
/// preprocess, then call the engine.
pub trait SM_HsmTrait: Sized + 'static {
    /// Event type dispatched to this HSM.
    type Evt;

    /// Return the top-most initial transition target.
    fn topInitial(me: &mut Self) -> SM_StatePtr<Self>;

    /// AO-level init. Setup `me`, then call `hsm.init(me)`.
    fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self);

    /// AO-level dispatch. Preprocess `e`, then call
    /// `hsm.dispatch(me, e)` if needed.
    fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt);
}

//============================================================================
// State descriptor (static pointer-tree node)
//============================================================================

/// Pointer to a static state descriptor row.
pub type SM_StatePtr<T> = &'static SM_HsmState<T>;

/// Entry action: mutates the data object.
pub type SM_ActionHandler<T> = fn(me: &mut T);

/// Exit action: mutates the data object. `curr` is the active leaf,
/// still unchanged during the exit walk (C `me->curr`).
pub type SM_ExitHandler<T> = fn(me: &mut T, curr: SM_StatePtr<T>);

/// Initial-transition action: mutates the data object, returns the
/// child target.
pub type SM_InitHandler<T> = fn(me: &mut T) -> SM_StatePtr<T>;

/// State handler: mutates the data object, reads the event by
/// reference.
pub type SM_StateHandler<T> =
    fn(me: &mut T, e: &<T as SM_HsmTrait>::Evt) -> SM_RetState<T>;

/// Return value from a state handler.
#[derive(Clone, Copy)]
pub enum SM_RetState<T>
where
    T: SM_HsmTrait,
{
    /// Event handled; machine remains in current state.
    HANDLED,
    /// Bubble event handling to the parent state.
    SUPER,
    /// Transition to a new state pointer.
    TRAN(SM_StatePtr<T>),
    /// History restore; dispatch treats this like `TRAN`.
    HIST(SM_StatePtr<T>),
}

/// Static state descriptor: one node in the pointer tree.
pub struct SM_HsmState<T>
where
    T: SM_HsmTrait,
{
    /// Parent state. `None` means the top state.
    pub super_: Option<SM_StatePtr<T>>,
    /// Optional initial transition taken after entering this state.
    pub init_: Option<SM_InitHandler<T>>,
    /// Optional action called when entering this state.
    pub entry_: Option<SM_ActionHandler<T>>,
    /// Optional action called when exiting this state.
    pub exit_: Option<SM_ExitHandler<T>>,
    /// Handler that consumes events, bubbles to super, or requests
    /// transition.
    pub handler_: SM_StateHandler<T>,
}

//============================================================================
// HSM engine: composed beside the data object
//============================================================================

/// Runtime engine. Owns only the current state pointer.
pub struct SM_Hsm<T>
where
    T: SM_HsmTrait,
{
    state: Option<SM_StatePtr<T>>,
}

impl<T> SM_Hsm<T>
where
    T: SM_HsmTrait,
{
    /// Direct child of `parent` on the path from `curr` (shallow
    /// history). Same role as C `SM_Hsm_childState_`.
    pub fn childState(
        curr: SM_StatePtr<T>,
        parent: SM_StatePtr<T>,
    ) -> SM_StatePtr<T> {
        let mut s = Some(curr);
        while let Some(state) = s {
            if let Some(super_) = state.super_ {
                if ptr::eq(super_, parent) {
                    return state;
                }
            }
            s = state.super_;
        }
        panic!("HSM childState: parent not on active path");
    }

    /// Create an empty HSM. Call `init` before dispatching events.
    pub const fn new() -> Self {
        Self { state: None }
    }

    /// Initialize from `topInitial`, then enter and follow `init_` links.
    pub fn init(&mut self, me: &mut T) {
        if self.state.is_some() {
            panic!("HSM init: already initialized");
        }

        let target = T::topInitial(me);
        let mut path = [None; SM_MAX_NEST_DEPTH_];
        let len = collectUntilTop(target, &mut path);

        enterPath(me, &path, len);
        self.state = Some(target);
        self.drillInit(me);
        self.requireStable();
    }

    /// Dispatch an event through the active state chain.
    pub fn dispatch(&mut self, me: &mut T, e: &T::Evt) {
        let curr = self.requireStable();
        let mut s = curr;

        loop {
            match (s.handler_)(me, e) {
                SM_RetState::HANDLED => return,
                SM_RetState::SUPER => match s.super_ {
                    Some(super_) => s = super_,
                    None => return,
                },
                SM_RetState::TRAN(target) | SM_RetState::HIST(target) => {
                    self.transition(me, curr, s, target);
                    return;
                }
            }
        }
    }

    fn drillInit(&mut self, me: &mut T) {
        let mut path = [None; SM_MAX_NEST_DEPTH_];

        loop {
            let curr = self.state.unwrap();
            let Some(init_) = curr.init_ else {
                break;
            };

            let target = init_(me);
            let len = collectUntilCurr(curr, target, &mut path);

            let mut idx = len;
            while idx > 0 {
                idx -= 1;
                let s = path[idx].unwrap();
                self.state = Some(s);
                if let Some(entry_) = s.entry_ {
                    entry_(me);
                }
            }
        }
    }

    fn transition(
        &mut self,
        me: &mut T,
        curr: SM_StatePtr<T>,
        source: SM_StatePtr<T>,
        target: SM_StatePtr<T>,
    ) {
        let mut path = [None; SM_MAX_NEST_DEPTH_];
        let len = collectUntilTop(target, &mut path);

        let mut pathIndex = 0usize;
        let mut reachedSource = false;
        let mut lcaFound = false;
        let mut s = curr;

        loop {
            if ptr::eq(s, source) {
                reachedSource = true;
            }

            if reachedSource
                && !(ptr::eq(s, source) && ptr::eq(target, source))
            {
                for idx in 0..len {
                    let ancestor = path[idx].unwrap();
                    if ptr::eq(s, ancestor) {
                        lcaFound = true;
                        pathIndex = idx;
                        break;
                    }
                }
            }

            if lcaFound {
                break;
            }

            if let Some(exit_) = s.exit_ {
                exit_(me, curr);
            }

            match s.super_ {
                Some(super_) => s = super_,
                None if reachedSource => {
                    pathIndex = len;
                    break;
                }
                None => panic!("HSM transition: source not on active path"),
            }
        }

        enterPath(me, &path, pathIndex);
        self.state = Some(target);
        self.drillInit(me);
        self.requireStable();
    }

    fn requireStable(&self) -> SM_StatePtr<T> {
        match self.state {
            Some(s) if s.init_.is_none() => s,
            Some(_) => panic!("HSM: configuration is not stable"),
            None => panic!("HSM: not initialized"),
        }
    }
}

impl<T> Default for SM_Hsm<T>
where
    T: SM_HsmTrait,
{
    fn default() -> Self {
        Self::new()
    }
}

//============================================================================
// Path helpers
//============================================================================

fn collectUntilTop<T: SM_HsmTrait>(
    target: SM_StatePtr<T>,
    path: &mut [Option<SM_StatePtr<T>>; SM_MAX_NEST_DEPTH_],
) -> usize {
    let mut len = 0usize;
    let mut cursor = Some(target);

    while let Some(s) = cursor {
        path[len] = Some(s);
        len += 1;
        cursor = s.super_;
    }

    len
}

fn collectUntilCurr<T: SM_HsmTrait>(
    curr: SM_StatePtr<T>,
    target: SM_StatePtr<T>,
    path: &mut [Option<SM_StatePtr<T>>; SM_MAX_NEST_DEPTH_],
) -> usize {
    let mut len = 0usize;
    let mut cursor = Some(target);

    while let Some(s) = cursor {
        if ptr::eq(s, curr) {
            if len == 0 {
                panic!("HSM drillInit: init_ target is not a descendant");
            }
            return len;
        }
        path[len] = Some(s);
        len += 1;
        cursor = s.super_;
    }

    panic!("HSM drillInit: init_ target is not a descendant")
}

fn enterPath<T: SM_HsmTrait>(
    me: &mut T,
    path: &[Option<SM_StatePtr<T>>; SM_MAX_NEST_DEPTH_],
    mut idx: usize,
) {
    while idx > 0 {
        idx -= 1;
        let s = path[idx].unwrap();
        if let Some(entry_) = s.entry_ {
            entry_(me);
        }
    }
}

//============================================================================
#[cfg(test)]
mod usage {
    use super::*;

    struct Mini {
        log: u8,
    }

    struct MiniApp {
        hsm: SM_Hsm<Mini>,
        data: Mini,
    }

    fn miniSInit(me: &mut Mini) -> SM_StatePtr<Mini> {
        me.log |= 0b0001;
        &MINI_CHILD
    }

    fn miniSEntry(me: &mut Mini) {
        me.log |= 0b0010;
    }

    fn miniS(_me: &mut Mini, _e: &()) -> SM_RetState<Mini> {
        SM_RetState::SUPER
    }

    fn miniChildEntry(me: &mut Mini) {
        me.log |= 0b10000;
    }

    fn miniChildExit(me: &mut Mini, _curr: SM_StatePtr<Mini>) {
        me.log |= 0b0100;
    }

    fn miniChild(me: &mut Mini, _e: &()) -> SM_RetState<Mini> {
        me.log |= 0b1000;
        SM_RetState::TRAN(&MINI_S)
    }

    static MINI_S: SM_HsmState<Mini> = SM_HsmState {
        super_: None,
        init_: Some(miniSInit),
        entry_: Some(miniSEntry),
        exit_: None,
        handler_: miniS,
    };

    static MINI_CHILD: SM_HsmState<Mini> = SM_HsmState {
        super_: Some(&MINI_S),
        init_: None,
        entry_: Some(miniChildEntry),
        exit_: Some(miniChildExit),
        handler_: miniChild,
    };

    impl SM_HsmTrait for Mini {
        type Evt = ();

        fn topInitial(_me: &mut Self) -> SM_StatePtr<Self> {
            &MINI_S
        }

        fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self) {
            me.log = 0;
            hsm.init(me);
        }

        fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt) {
            hsm.dispatch(me, e);
        }
    }

    impl MiniApp {
        fn init(&mut self) {
            Mini::init(&mut self.hsm, &mut self.data);
        }

        fn dispatch(&mut self, e: &()) {
            Mini::dispatch(&mut self.hsm, &mut self.data, e);
        }
    }

    #[test]
    fn actionsMutateTheData() {
        let mut app = MiniApp {
            hsm: SM_Hsm::new(),
            data: Mini { log: 0 },
        };

        app.init();
        assert_eq!(app.data.log, 0b0001 | 0b0010 | 0b10000);

        app.dispatch(&());
        assert_eq!(app.data.log, 0b0001 | 0b0010 | 0b10000 | 0b1000 | 0b0100);
    }
}

//============================================================================
#[cfg(test)]
mod hist {
    use super::*;

    const AT_S: u8 = 1;
    const AT_A: u8 = 2;
    const AT_OUT: u8 = 4;

    enum HistEvt {
        LEAVE,
        RESTORE,
    }

    struct HistData {
        histS: Option<SM_StatePtr<HistData>>,
        at: u8,
    }

    fn histSInit(_me: &mut HistData) -> SM_StatePtr<HistData> {
        &HIST_A
    }

    fn histSEntry(me: &mut HistData) {
        me.at = AT_S;
    }

    fn histSExit(me: &mut HistData, curr: SM_StatePtr<HistData>) {
        me.histS = Some(SM_Hsm::childState(curr, &HIST_S));
    }

    fn histS(_me: &mut HistData, e: &HistEvt) -> SM_RetState<HistData> {
        match e {
            HistEvt::LEAVE => SM_RetState::TRAN(&HIST_OUT),
            HistEvt::RESTORE => SM_RetState::SUPER,
        }
    }

    fn histAEntry(me: &mut HistData) {
        me.at = AT_A;
    }

    fn histA(_me: &mut HistData, e: &HistEvt) -> SM_RetState<HistData> {
        match e {
            HistEvt::LEAVE => SM_RetState::SUPER,
            _ => SM_RetState::SUPER,
        }
    }

    fn histOutEntry(me: &mut HistData) {
        me.at = AT_OUT;
    }

    fn histOut(me: &mut HistData, e: &HistEvt) -> SM_RetState<HistData> {
        match e {
            HistEvt::RESTORE => match me.histS {
                Some(h) => SM_RetState::HIST(h),
                None => SM_RetState::HANDLED,
            },
            _ => SM_RetState::SUPER,
        }
    }

    static HIST_S: SM_HsmState<HistData> = SM_HsmState {
        super_: None,
        init_: Some(histSInit),
        entry_: Some(histSEntry),
        exit_: Some(histSExit),
        handler_: histS,
    };

    static HIST_A: SM_HsmState<HistData> = SM_HsmState {
        super_: Some(&HIST_S),
        init_: None,
        entry_: Some(histAEntry),
        exit_: None,
        handler_: histA,
    };

    static HIST_OUT: SM_HsmState<HistData> = SM_HsmState {
        super_: None,
        init_: None,
        entry_: Some(histOutEntry),
        exit_: None,
        handler_: histOut,
    };

    impl SM_HsmTrait for HistData {
        type Evt = HistEvt;

        fn topInitial(me: &mut Self) -> SM_StatePtr<Self> {
            me.histS = Some(&HIST_A);
            &HIST_S
        }

        fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self) {
            hsm.init(me);
        }

        fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt) {
            hsm.dispatch(me, e);
        }
    }

    #[test]
    fn shallowHistRestoresDirectChild() {
        let mut hsm = SM_Hsm::new();
        let mut data = HistData { histS: None, at: 0 };

        HistData::init(&mut hsm, &mut data);
        assert_eq!(data.at, AT_A);

        HistData::dispatch(&mut hsm, &mut data, &HistEvt::LEAVE);
        assert_eq!(data.at, AT_OUT);
        assert!(ptr::eq(data.histS.unwrap(), &HIST_A));

        HistData::dispatch(&mut hsm, &mut data, &HistEvt::RESTORE);
        assert_eq!(data.at, AT_A);
    }
}

//============================================================================
#[cfg(test)]
mod drill {
    use super::*;

    struct Data;

    fn parentInit(_me: &mut Data) -> SM_StatePtr<Data> {
        &ORPHAN
    }

    fn handler(_me: &mut Data, _e: &()) -> SM_RetState<Data> {
        SM_RetState::HANDLED
    }

    static PARENT: SM_HsmState<Data> = SM_HsmState {
        super_: None,
        init_: Some(parentInit),
        entry_: None,
        exit_: None,
        handler_: handler,
    };

    static ORPHAN: SM_HsmState<Data> = SM_HsmState {
        super_: None,
        init_: None,
        entry_: None,
        exit_: None,
        handler_: handler,
    };

    impl SM_HsmTrait for Data {
        type Evt = ();

        fn topInitial(_me: &mut Self) -> SM_StatePtr<Self> {
            &PARENT
        }

        fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self) {
            hsm.init(me);
        }

        fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt) {
            hsm.dispatch(me, e);
        }
    }

    #[test]
    #[should_panic(expected = "init_ target is not a descendant")]
    fn initTargetMustBeDescendant() {
        let mut hsm = SM_Hsm::new();
        let mut data = Data;
        Data::init(&mut hsm, &mut data);
    }
}

//============================================================================
#[cfg(test)]
mod chain {
    use super::*;

    struct Data;

    fn handler(_me: &mut Data, _e: &()) -> SM_RetState<Data> {
        SM_RetState::HANDLED
    }

    static S: SM_HsmState<Data> = SM_HsmState {
        super_: None,
        init_: None,
        entry_: None,
        exit_: None,
        handler_: handler,
    };

    impl SM_HsmTrait for Data {
        type Evt = ();

        fn topInitial(_me: &mut Self) -> SM_StatePtr<Self> {
            &S
        }

        fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self) {
            hsm.init(me);
        }

        fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt) {
            hsm.dispatch(me, e);
        }
    }

    #[test]
    #[should_panic(expected = "not initialized")]
    fn dispatchRequiresInit() {
        let mut hsm = SM_Hsm::new();
        let mut data = Data;
        Data::dispatch(&mut hsm, &mut data, &());
    }

    #[test]
    #[should_panic(expected = "already initialized")]
    fn initRequiresUnbound() {
        let mut hsm = SM_Hsm::new();
        let mut data = Data;
        Data::init(&mut hsm, &mut data);
        Data::init(&mut hsm, &mut data);
    }
}
