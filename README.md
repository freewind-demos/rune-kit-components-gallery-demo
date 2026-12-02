# rune-kit-components-gallery-demo

![Inputs](shots/inputs.png)

## 简介

把 [Rune](https://github.com/anomalyco/rune) 的组件库 `rune-kit` 摊开摆一遍：七个分类、几十个组件，全部是真组件，能点、能输入、能拖。

Rune 是一个用 Rust 自己画界面的原生 UI 框架：布局、文字排版、输入编辑都在 Rust 里，最后由 GPU 画出来。`rune-kit` 是它官方的组件层——输入框、按钮、卡片、表格、浮层、图表、编辑器，都在这一个 crate 里。这个 demo 不写业务，只做陈列馆：左边一条窄导航切换分类，右边一页一页把组件按原样摆出来。

七个分类，一页一件事：

- **Inputs**：TextInput、Field、TextArea、Checkbox、Switch、RadioGroup、SegmentedControl、Slider、NumberField、ColorPicker、Select、Combobox、DatePicker、DateField、DateTimeField、TimeField、ShortcutRecorder
- **Buttons**：Button 的九种变体、五档尺寸、IconButton、带快捷键提示的按钮
- **Display**：Card、Badge、Divider、Keybind、List、Accordion、Collapsible、RollingText、Table、Note、SortableList、ImageZoom
- **Overlays**：Popover、Tooltip、HoverCard、Menu、PopupList、Dialog、Toast
- **Feedback**：ToastStack（另外还有 Spinner、Loader、Progress、ProgressCircle）
- **Rich**：CodeEditor、Markdown、BarChart、LineChart、DiffView
- **Shell**：Toolbar、Sidebar、SplitPane、TabStrip、SplitView

![Display](shots/display.png)

## 快速开始

### 环境要求

- Rust 1.85+（Rune 的依赖用到了 2024 edition）
- macOS / Windows / Linux，能访问 GitHub（首次编译要拉 Rune 的源码）

### 运行

```bash
# 打开窗口
cargo run

# 不开窗口，直接渲染一张 PNG
cargo run -- --snap out.png --scale 2 --size 1000x800

# 指定分类截图
cargo run -- --snap display.png --scene display --scale 2 --size 1000x800
```

首次编译要几分钟：Rune 会把 wgpu、winit、Parley 这一整套图形栈编一遍。

`shots/` 里是各个分类的整页截图，都是上面这条命令生成的。窗口高度按内容给：`inputs` 有十七个组件，用 1000x1620；`display` 有十一个，用 1000x1240；`shell` 四个，用 1000x900；其余用 1000x900。

```bash
cargo run -- --snap shots/inputs.png  --scene inputs  --scale 2 --size 1000x1620 --at 1.0
cargo run -- --snap shots/display.png --scene display --scale 2 --size 1000x1240 --at 1.0
for s in buttons overlays dialog feedback rich shell; do
  cargo run -- --snap shots/$s.png --scene $s --scale 2 --size 1000x900 --at 1.0
done
```

`overlays` 场景会同时打开 Popover、Tooltip、HoverCard 和 Menu，一次看清浮层的层次；`dialog` 场景只开对话框，方便单独看它。

## 注意事项

**Rune 还没发正式版，必须固定到同一个 dev 提交。** `rune`、`rune-kit`、`rune-theme-opencode` 三个依赖都写成同一个 `rev`；Rune 还改过几个第三方 crate（wgpu-hal、naga、winit、sctk-adwaita、parley_engine、accesskit 系列），这些改动不在 crates.io 上，所以 `[patch.crates-io]` 里的九行也必须指向**同一个 rev**。升级 Rune 时这些行要一起改，否则会报 `Patch was not used` 或者直接编译失败。

**大部分组件不是纯展示，需要你给它状态。** 输入类组件要用 `.on_edit(|s| &mut s.field)` 把运行时的修改写回自己的模型；浮层要用 `.open(bool)` + `.on_close(...)` 自己管开关；`Table` 需要 `TableState` 加上取数据、取长度、取行 id 四组闭包。这些都放在 `App` 里，`view` 只读。

**陈列馆之外只剩两类。** 一类是根本没有外观的：`CalendarMonth` / `MonthGrid` 是日历的数据类型（`DatePicker` 内部用它算格子），`Grip` 是一次拖拽的状态枚举，`ScrollBar` 是滚动区内部用的样式与几何，`Disclosure` / `Dismiss` / `FloatingPlacement` / `RovingFocus` 是 headless 行为层，只给键盘、关闭、定位、焦点用。

另一类要整扇窗口：`Page` 和 `WindowTitlebar` 围绕真实窗口的交通灯与标题栏排版，塞进一张 360 点的卡片没有意义，所以单独做了一个 [rust-rune-window-shell-demo](https://github.com/freewind-demos/rust-rune-window-shell-demo)。原先因为「要真素材」而没收进来的 `ImageZoom`、`DiffView`、`ToastStack` 这一轮都补上了：图片用自己生成的极光图（`assets/aurora.rgba`，640×426 裸 RGBA，省掉运行时解码），差异用两版 `src/app.rs` 文本现场 `FileDiff::from_texts`，通知用一个真队列（三条预置 + 一个「Push a toast」按钮）。

**两块卡片并排时是等高拉伸的。** `pair()` 用默认的 `align-items: stretch`，所以左右两张卡会取较高的那张的高度。遇到内容少的组件（比如 NumberField 和 ColorPicker 并排），空出来的地方就是布局本身的样子，不是画错了。

## 教程

### 1. 关键概念

Rune 的界面是一个纯函数：`fn view(&self, k: &Kit, layer: &mut Vec<El>) -> El`。每次状态变化，框架重跑一遍 `view`，拿到一棵元素树，再和上一帧比对、做动画、交给 GPU 画。

- 状态放在你自己的 `App` 里：当前分类、每个组件的值、每个浮层的开关。
- 布局用 `col()` / `row()` / `el()` 拼出来，尺寸、间距、颜色都是链式调用。
- `Kit` 是一套主题令牌：颜色（`k.c`）、字号（`k.ty`）、圆角（`k.radius`）、间距。`Kit::neutral(true)` 是浅色主题，换成 `false` 就是深色。
- `layer` 是一个独立的元素列表，专门放浮层：Popover、Menu、Dialog、Toast 都往这里 push，最后盖在整页之上，不参与主布局的排版。

### 2. demo 的结构

窗口 1000×660，分成左右两条：

1. 左边 200 宽的窄导航：上面是 `rune-kit / component gallery` 两行标题，下面是七个分类，每个 32 点高，选中项底色变深。
2. 右边内容区：24 点内边距，一行标题（分类名 + 一句英文说明），下面是可滚动的卡片流。
3. 卡片统一 360 宽，两块一行；横跨整行的组件用 `panel_wide`，占满宽度。

分类切换就是改 `App.tab`：

```rust
row()
    .key(format!("tab-{i}"))
    .h(32.0)
    .px(10.0)
    .fill(if active { k.c.layer_02 } else { k.c.bg_base }) // 选中项给底色
    .on_press(move |a: &mut App| a.tab = i)                // 点一下就换页
```

`view` 里按 `tab` 分派到七个 `sections` 函数，每个函数只负责自己那一页的元素树。

### 3. 输入类组件的接线

所有输入组件都是「组件持有交互 + 你的状态持有值」，中间用回调连起来。几种典型写法：

```rust
// 文本：编辑时把 &mut TextEdit 交给组件
TextInput::new(&a.name)
    .on_edit(|a: &mut App| &mut a.name)
    .build(k)

// 数字：状态是一个 NumberFieldState
NumberField::new(&a.number)
    .on_edit(|a: &mut App| &mut a.number)
    .build(k)

// 开关：组件只拿当前值，翻转时回调里自己改
Switch::new(a.switch_on)
    .label("Notifications")
    .on_toggle(|a: &mut App| a.switch_on = !a.switch_on)
    .build(k)

// 下拉：自己管展开状态，选中后写回下标
Select::new("plan", &plans)
    .appearance(SelectAppearance::Field)
    .current(Some(plans[a.select]))
    .open(a.select_open)
    .on_toggle(|a: &mut App| a.select_open = !a.select_open)
    .on_close(|a: &mut App| a.select_open = false)
    .on_choose(|a: &mut App, value, _| {
        a.select = match value { "Starter" => 0, "Pro" => 1, _ => 2 };
        a.select_open = false;
    })
    .build(k, layer) // Select 的弹层要进 layer
```

日期、时间、颜色、快捷键录制器都走同一套：状态里放 `DatePickerState`、`TimeFieldState`、`Hsv`、`ShortcutRecorderState`，组件通过 `&a.xxx` 读写。

### 4. 浮层的摆法

浮层都是「触发器 + 开关 + 关闭回调」，最后 `.build(k, layer)`：

```rust
Popover::new("pop")
    .trigger(Button::new("Open popover").build(k))
    .open(a.pop)
    .on_close(|a: &mut App| a.pop = false)
    .child(text("Any element can live here."))
    .build(k, layer)
```

Dialog 和 Toast 更直接——它们没有 trigger，状态为真就往 `layer` 里 push 一个：

```rust
Dialog::new("dialog", "Delete workspace?")
    .description("This action cannot be undone.")
    .width(420.0)
    .fit()                    // 按内容高度收缩，不铺满整屏
    .child(dialog_body)       // 正文自己带 padding，fit 后才不贴边
    .open(a.dialog)
    .on_close(|a: &mut App| a.dialog = false)
    .build(k, layer);

if a.toast {
    layer.push(ToastRegion::new().toast(
        Toast::new("download", "Download started")
            .description("23% · 2 min left")
            .icon(k, &ic::DOWNLOAD)
            .closable()
            .action(k, "Run in background", true, |a: &mut App, _| a.toast = false)
            .build(k),
    ).build(k));
}
```

### 5. 表格和代码编辑器要显式高度

`Table` 的行是虚拟化的：它得知道自己有多高，才知道该画哪几行。所以根节点上要给高度，不能只靠父容器 `grow`：

```rust
Table::new(
    |a: &App| &a.table,             // 只读访问表格状态
    |a: &mut App| &mut a.table,     // 可写访问（排序、列宽）
    |_: &App| 4usize,               // 行数
    |_: &App, i: usize| Cow::Owned(format!("row-{i}")), // 行 id
)
    .column(TableColumn::new("branch", "Branch").flex(1.0).min(140.0).sortable())
    .cell(|_, i, col| Cell::text(["main", "release", "feat/ui"][i % 3]))
    .build(a, k)
    .h(200.0) // 不给高度，只画表头不画行
```

`CodeEditor` 同理，`rows(n)` 或固定高度二选一。这是 Rune 里所有「带视口」的组件的共性：卡片高度不会自动撑开它。

### 6. 需要外部状态的几件

后加的这几个组件都不是「给了值就能画」，各自要一份状态或一个锚点：

```rust
// 日期字段：值存在 DateFieldState 里，日历弹层要进 layer
DateField::new(&a.date_field).label("Ship date").build(k, layer)
DateTimeField::new(&a.dt_field).label("Release at").build(k)  // 日期 + 时刻

// 排序列表：App 里放一个 SortableState 管拖拽，每一行自己画成卡片
SortableList::new("render-order")
    .label("Render order")
    .items(items)                                  // SortableItem::new(id, label, content)
    .state(&a.sort, |a: &mut App| &mut a.sort)     // 拖拽过程写在这个状态里
    .build(k)

// 候选列表：挂在某个 key 的元素下面
PopupList::new("commands", "cmd-anchor")
    .open(a.cmd_open)
    .items([PopupItem::new("build", "Build project")])
    .on_choose(|a: &mut App, id, _| { a.chosen = id.into(); a.cmd_open = false; })
    .on_close(|a: &mut App| a.cmd_open = false)
    .build(k, layer);                              // 直接挂到 layer，不占主布局

// 标签条：选中的 id 由你维护
TabStrip::new("strip", TabOrientation::Horizontal)
    .tabs([TabItem::new("design", "Design").closable(false)])  // 不给 icon 会画成空方块
    .active(Some("design"))
    .on_select(|a: &mut App, id, _| { /* 记下 id */ })
    .build(k)

// 整页外壳：侧栏是一个 PaneState，拖动时它会改自己的宽度
SplitView::new(main)
    .sidebar(&a.pane, |a: &mut App| &mut a.pane, sidebar)
    .hide_sidebar_toggle()
    .build(k)
```

`TabStrip` 的每一格默认带关闭按钮，演示里用 `.closable(false)` 关掉；`TabItem` 的图标槽位不给 `icon(...)` 会画成一个小方块，所以每个标签都配了一个图标。`SplitView` 会自己占满父容器，放进卡片时要套一个固定高度并 `clip_soft` 的盒子。

### 7. 素材和差异由 demo 自己造

这三个组件以前被跳过，是因为它们不替你准备数据。缺的数据都能在 demo 里当场造出来：

```rust
// 图片：640x426 的裸 RGBA 直接变成 Pixels，不需要解码依赖
aurora: Pixels::from_rgba(640, 426, include_bytes!("../assets/aurora.rgba").to_vec()),

// 差异：两份文本交给 FileDiff，它自己算 hunk
diff: DiffState::new(vec![FileDiff::from_texts("src/app.rs", OLD, NEW)]),
```

`ImageZoom` 的载体是 `Stage`：

```rust
let picture = el().key("aurora-picture").pixels(&a.aurora); // 带 key 的图片元素
let stage = Stage::new(|a: &mut App| &mut a.zoom, [640.0, 426.0], picture)
    .grows(true)                       // 小图放大到容器
    .build(&a.zoom, k, [332.0, 230.0]); // 舞台自己认识的尺寸
```

`Stage` 的根元素是 `w_full().grow(1.0)`，**自己不会长高**，放在卡片里必须套一个固定高度（这里 230）并且把同一个尺寸传给 `build`，否则舞台是零高、只剩一个标题。它也不会去量真实宽度，所以外层盒子给多少，第三个参数就写多少。

`DiffView` 只要一个 `DiffState`：

```rust
DiffView::new(|a: &App| &a.diff, |a: &mut App| &mut a.diff) // 读、写两个取用口
    .build(a, k)
```

`ToastStack` 是队列，不是渲染器：`step(ToastEvent::Shown { .. })` 往里塞，渲染还得自己遍历 `entries()`，每条交给 `Toast`：

```rust
toasts.step(ToastEvent::Shown {
    key: "build".into(),
    options: ToastBody { title: "Build finished".into(), desc: "in 1.2s".into() },
    secs: None, // 不自动消失
    now: 0.0,
});

toasts.entries().iter().map(|e| {
    Toast::new(e.key.clone(), e.options.title.clone())
        .description(e.options.desc.clone())
        .build(k)
})
```

`ToastStack<O>` 的 `O` 是应用自己的通知数据；队列负责顺序、计时和去重，长什么样由 `Toast` 决定。

### 8. 无头截图与场景

Rune 可以在没有显示器的环境里渲染，`--scene` 用来跑预设状态：

```bash
cargo run -- --snap shell.png --scene shell --scale 2 --size 1000x800 --at 0.8
```

- `--scene` 选中某个分类（`inputs` / `buttons` / `display` / `overlays` / `dialog` / `feedback` / `rich` / `shell`）
- `--size WxH` 指定窗口尺寸，内容比窗口高时会被滚动裁掉，所以长页面截图要放大高度
- `--at 0.8` 等动画稳定后再截，避免浮层还在淡入

想要更真实的检查，可以配 `--script` 回放鼠标键盘：

```json
{"events": [
  {"t": 0.2, "type": "tap", "x": 120, "y": 200},
  {"t": 0.4, "type": "type", "text": "Rune", "every": 0.03}
]}
```
