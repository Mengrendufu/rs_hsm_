# rs_hsm_

`no_std` 层级状态机引擎。调度语义对齐
[sm_hsm](https://github.com/Mengrendufu/sm_hsm)
（QM/QP C：冒泡、`TRAN`/`HIST`、`entry_`/`exit_`/`init_`）。

## 组合形状

引擎和 handler 上下文并排，不要把 `SM_Hsm` 嵌进 `me`。

```text
App { hsm: SM_Hsm<Ctx>, aoCtx: Ctx }
Ctx  impl SM_HsmTrait   // foo、hist、事件类型
```

`init` / `dispatch` 是 AO 包装：预处理后调用 `hsm.init(me)` /
`hsm.dispatch(me, e)`。事件按引用派发，一种 `Evt`（枚举可带 payload）。

## 状态图

节点是静态 `SM_HsmState`，用 `&'static` 指针互链，不查 ID 表。

- `super_`：父状态；`None` 为顶
- `handler_` 返回 `HANDLED` / `SUPER` / `TRAN(ptr)` / `HIST(ptr)`
- 浅历史：`SM_Hsm::childState(curr, parent)`
- 深历史：退出时把 `curr` 存进 `Ctx`

公开契约：`init` 一次；`dispatch` 时必须已是稳定组态（当前态没有未走的
`init_`）。未绑定就 `dispatch`、重复 `init`、`init_` 目标不是子孙会 panic。
`SUPER` 到顶仍无人处理，只是丢掉该事件。

## 最小用法

```rust
impl SM_HsmTrait for Ctx {
    type Evt = Sig;
    fn topInitial(me: &mut Self) -> SM_StatePtr<Self> { &S }
    fn init(hsm: &mut SM_Hsm<Self>, me: &mut Self) { hsm.init(me); }
    fn dispatch(hsm: &mut SM_Hsm<Self>, me: &mut Self, e: &Self::Evt) {
        hsm.dispatch(me, e);
    }
}

impl App {
    fn init(&mut self) { Ctx::init(&mut self.hsm, &mut self.aoCtx); }
    fn dispatch(&mut self, e: &Sig) {
        Ctx::dispatch(&mut self.hsm, &mut self.aoCtx, e);
    }
}
```

完整状态树见 `examples/smhsmtst/model.rs`（C `smhsmtst.c` 移植）。
板级输出和 panic 收口在 `examples/smhsmtst/bsp.rs`（host 用 `print`/`set_hook`，
固件换成串口和 `#[panic_handler]`）。

```bash
cargo test
cargo run --example smhsmtst
```
