//============================================================================
#![no_std]
use core::ptr;

//============================================================================
pub trait HsmTrait
where
    Self: Sized + 'static,
{
    type Event;
    fn top_initial(me: &mut Self) -> StateRef<Self>;
}

//============================================================================
pub use Option::None as SM_HSM_TOP;

//============================================================================
pub type StateRef<T> = &'static SM_State<T>;
pub type EntryAction<T> = fn(&mut T);
pub type ExitAction<T> = fn(&mut T, StateRef<T>);
pub type InitAction<T> = fn(&mut T) -> StateRef<T>;
#[allow(type_alias_bounds)]
pub type StateHandler<T>
where
    T: HsmTrait,
= fn(&mut T, &T::Event) -> HsmStateRet<T>;

//============================================================================
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub enum HsmStateRet<T>
where
    T: HsmTrait,
{
    SM_HANDLED,
    SM_SUPER,
    SM_TRANSITION(StateRef<T>),
    SM_HISTORY(StateRef<T>),
}

#[cfg(feature = "debug")]
impl<T> core::fmt::Debug for HsmStateRet<T>
where
    T: HsmTrait,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::SM_HANDLED => f.write_str("SM_HANDLED"),
            Self::SM_SUPER => f.write_str("SM_SUPER"),
            Self::SM_TRANSITION(state) => f
                .debug_tuple("SM_TRANSITION")
                .field(&(*state as *const SM_State<T>))
                .finish(),
            Self::SM_HISTORY(state) => f
                .debug_tuple("SM_HISTORY")
                .field(&(*state as *const SM_State<T>))
                .finish(),
        }
    }
}

impl<T> PartialEq for HsmStateRet<T>
where
    T: HsmTrait,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::SM_HANDLED, Self::SM_HANDLED) => true,
            (Self::SM_SUPER, Self::SM_SUPER) => true,
            (Self::SM_TRANSITION(a), Self::SM_TRANSITION(b)) => {
                ptr::eq(*a, *b)
            }
            (Self::SM_HISTORY(a), Self::SM_HISTORY(b)) => ptr::eq(*a, *b),
            _ => false,
        }
    }
}

impl<T> Eq for HsmStateRet<T>
where
    T: HsmTrait,
{
}

//============================================================================
#[allow(non_camel_case_types)]
pub struct SM_State<T>
where
    T: HsmTrait,
{
    pub parent: Option<StateRef<T>>,
    pub init: Option<InitAction<T>>,
    pub entry: Option<EntryAction<T>>,
    pub exit: Option<ExitAction<T>>,
    pub handler: StateHandler<T>,
}

pub struct Hsm<T, const DEPTH: usize = 5>
where
    T: HsmTrait,
{
    state: StateRef<T>,
}

impl<T, const DEPTH: usize> Hsm<T, DEPTH>
where
    T: HsmTrait,
{
    pub fn init(me: &mut T) -> Self {
        let target = T::top_initial(me);
        let mut path = [None; DEPTH];
        let len = collect_to_top(target, &mut path);
        enter_path(me, &path, len);
        let mut hsm = Self { state: target };
        hsm.drill_init(me);
        hsm
    }

    pub fn dispatch(&mut self, me: &mut T, event: &T::Event) {
        let curr = self.state;
        let mut state = curr;
        loop {
            match (state.handler)(me, event) {
                HsmStateRet::SM_HANDLED => return,
                HsmStateRet::SM_SUPER => match state.parent {
                    Some(parent) => state = parent,
                    None => return,
                },
                HsmStateRet::SM_TRANSITION(target)
                | HsmStateRet::SM_HISTORY(target) => {
                    self.transition(me, curr, state, target);
                    return;
                }
            }
        }
    }

    fn drill_init(&mut self, me: &mut T) {
        let mut path = [None; DEPTH];
        loop {
            let curr = self.state;
            let Some(init) = curr.init else {
                break;
            };
            let target = init(me);
            let len = collect_below(curr, target, &mut path);
            let mut idx = len;
            while idx > 0 {
                idx -= 1;
                let state = path[idx].unwrap();
                self.state = state;
                if let Some(entry) = state.entry {
                    entry(me);
                }
            }
        }
    }

    fn transition(
        &mut self,
        me: &mut T,
        curr: StateRef<T>,
        source: StateRef<T>,
        target: StateRef<T>,
    ) {
        let mut source_path = [None; DEPTH];
        let source_len = collect_to_top(source, &mut source_path);
        let mut target_path = [None; DEPTH];
        let target_len = collect_to_top(target, &mut target_path);
        let lca = common_ancestor(
            &source_path,
            source_len,
            &target_path,
            target_len,
        );
        let boundary = if ptr::eq(source, target) {
            source.parent
        } else {
            lca
        };

        let mut entry_path = [None; DEPTH];
        let mut entry_len = 0;
        let mut cursor = Some(target);
        while let Some(state) = cursor {
            if let Some(stop) = boundary {
                if ptr::eq(state, stop) {
                    break;
                }
            }
            if entry_len == DEPTH {
                panic!("state nesting exceeds DEPTH");
            }
            entry_path[entry_len] = Some(state);
            entry_len += 1;
            cursor = state.parent;
        }

        let mut state = curr;
        let mut reached_source = ptr::eq(state, source);
        loop {
            if let Some(stop) = boundary {
                if ptr::eq(state, stop) {
                    if !reached_source {
                        panic!("transition source is not on the active path");
                    }
                    break;
                }
            }
            if let Some(exit) = state.exit {
                exit(me, curr);
            }
            match state.parent {
                Some(parent) => {
                    state = parent;
                    if ptr::eq(state, source) {
                        reached_source = true;
                    }
                }
                None => {
                    if !reached_source {
                        panic!("transition source is not on the active path");
                    }
                    break;
                }
            }
        }

        enter_path(me, &entry_path, entry_len);
        self.state = target;
        self.drill_init(me);
    }
}

//============================================================================
pub fn child_state<T>(curr: StateRef<T>, parent: StateRef<T>) -> StateRef<T>
where
    T: HsmTrait,
{
    let mut cursor = Some(curr);
    while let Some(state) = cursor {
        if let Some(super_state) = state.parent {
            if ptr::eq(super_state, parent) {
                return state;
            }
        }
        cursor = state.parent;
    }
    panic!("child_state: parent is not on the active path");
}
//............................................................................
fn collect_to_top<T, const DEPTH: usize>(
    target: StateRef<T>,
    path: &mut [Option<StateRef<T>>; DEPTH],
) -> usize
where
    T: HsmTrait,
{
    let mut len = 0;
    let mut cursor = Some(target);
    while let Some(state) = cursor {
        if len == DEPTH {
            panic!("state nesting exceeds DEPTH");
        }
        path[len] = Some(state);
        len += 1;
        cursor = state.parent;
    }
    len
}
//............................................................................
fn collect_below<T, const DEPTH: usize>(
    ancestor: StateRef<T>,
    target: StateRef<T>,
    path: &mut [Option<StateRef<T>>; DEPTH],
) -> usize
where
    T: HsmTrait,
{
    let mut len = 0;
    let mut cursor = Some(target);
    while let Some(state) = cursor {
        if ptr::eq(state, ancestor) {
            if len == 0 {
                panic!("init target is not a descendant");
            }
            return len;
        }
        if len == DEPTH {
            panic!("state nesting exceeds DEPTH");
        }
        path[len] = Some(state);
        len += 1;
        cursor = state.parent;
    }
    panic!("init target is not a descendant");
}
//............................................................................
fn common_ancestor<T>(
    source_path: &[Option<StateRef<T>>],
    source_len: usize,
    target_path: &[Option<StateRef<T>>],
    target_len: usize,
) -> Option<StateRef<T>>
where
    T: HsmTrait,
{
    let mut lca = None;
    let mut depth = 0;
    while depth < source_len && depth < target_len {
        let source = source_path[source_len - 1 - depth].unwrap();
        let target = target_path[target_len - 1 - depth].unwrap();
        if !ptr::eq(source, target) {
            break;
        }
        lca = Some(source);
        depth += 1;
    }
    lca
}
//............................................................................
fn enter_path<T, const DEPTH: usize>(
    me: &mut T,
    path: &[Option<StateRef<T>>; DEPTH],
    mut len: usize,
) where
    T: HsmTrait,
{
    while len > 0 {
        len -= 1;
        let state = path[len].unwrap();
        if let Some(entry) = state.entry {
            entry(me);
        }
    }
}
