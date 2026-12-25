# rs_hsm_

`no_std` 层级状态机引擎，调度语义对齐
[sm_hsm](https://github.com/Mengrendufu/sm_hsm)。

## 形状

引擎和上下文并排：

```text
SmHsmTst { hsm: Hsm<SmHsmTstCtx>, ao_ctx: SmHsmTstCtx }
SmHsmTstCtx  impl HsmTrait
```

`HsmTrait` 只描述机器：事件类型与顶层初始转移。

```rust
pub trait HsmTrait: Sized + 'static {
    type Event;
    fn top_initial(me: &mut Self) -> StateRef<Self>;
}
```

状态是静态 `SM_State<T>` 节点，用 `&'static` 指针互链。
`Hsm::init(me)` 完成 top-initial、entry 与 `init` 下钻；
`Hsm::dispatch(me, event)` 按引用派发事件。

```rust
pub enum HsmStateRet<T: HsmTrait> {
    SM_HANDLED,
    SM_SUPER,
    SM_TRANSITION(StateRef<T>),
    SM_HISTORY(StateRef<T>),
}

pub struct Hsm<T: HsmTrait, const DEPTH: usize = 5> { state: StateRef<T> }

impl<T: HsmTrait, const DEPTH: usize> Hsm<T, DEPTH> {
    pub fn init(me: &mut T) -> Self;
    pub fn dispatch(&mut self, me: &mut T, event: &T::Event);
}

pub fn child_state<T: HsmTrait>(curr: StateRef<T>, parent: StateRef<T>) -> StateRef<T>;
```

- `DEPTH` 控制最大嵌套深度，默认 5
- `parent: SM_HSM_TOP` 表示顶层状态
- 浅历史：`child_state(curr, parent)`
- 深历史：退出时把 `curr` 存进上下文
- 契约失败一律 panic：init 目标非子孙、转移 source 不在活跃路径、`child_state` 的 parent 不在路径、嵌套超限
- `SM_SUPER` 到顶仍无人处理时丢弃事件
- `debug` feature（默认关闭）启用 `HsmStateRet` 的 `Debug` 实现

完整状态树见 `examples/smhsmtst/smhsmtst.rs`，host 输出与 panic 收口在
`examples/smhsmtst/bsp.rs`。

```bash
cargo test
cargo run --example smhsmtst
```
