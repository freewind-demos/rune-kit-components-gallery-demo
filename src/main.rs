//! rune-kit 组件陈列馆：左边是分类，右边是当前分类下所有组件的样张。
//! `cargo run` 打开窗口；`cargo run -- --snap inputs.png --scene inputs --scale 2` 直接出图。

#![forbid(unsafe_code)] // demo 里不允许 unsafe

mod sections; // 每个分类的样张代码放在单独文件里，保持 main 只负责外壳

use rune::tok::{self, type_}; // 语义色与字号
use rune::{AppSpec, Cx, El, Pixels, ScrollSpec, TextEdit, col, row, text}; // 框架基础件
use rune_kit::diff::{DiffState, FileDiff};
use rune_kit::{
    ComboboxState, DateFieldState, DatePickerState, DateTimeFieldState, Hsv, Kit, NumberFieldState, PaneState,
    ShortcutRecorderState, SortableState, StageZoom, TableState, TimeFieldState, ToastEvent, ToastStack,
}; // 主题令牌与带状态的组件

/// 分类名：左边导航和截图场景共用同一份列表
pub const TABS: [&str; 7] = ["Inputs", "Buttons", "Display", "Overlays", "Feedback", "Rich", "Shell"];

/// 每个分类的说明，显示在标题右边
pub const TAB_NOTES: [&str; 7] = [
    "fields, pickers, toggles",
    "variants, sizes, icons",
    "cards, lists, tables",
    "popover, menu, toast",
    "spinners and progress",
    "code, markdown, charts",
    "panes and toolbars",
];

/// 应用状态：除了当前分类，还放着每个组件自己的小模型
/// ToastStack 里一条通知的内容：标题 + 一行说明
#[derive(Clone)]
pub struct ToastBody {
    pub title: String,
    pub desc: String,
}

pub struct App {
    pub tab: usize,          // 当前选中的分类下标
    pub name: TextEdit,      // TextInput 的值
    pub notes: TextEdit,     // TextArea 的值
    pub search: TextEdit,    // List 搜索框的值
    pub code: TextEdit,      // CodeEditor 的源码
    pub checked: bool,       // Checkbox 是否勾选
    pub switch_on: bool,     // Switch 是否打开
    pub radio: usize,        // RadioGroup 选中第几项
    pub volume: f32,         // Slider 的值
    pub segment: usize,      // SegmentedControl 选中第几段
    pub number: NumberFieldState,            // NumberField 的值
    pub select: usize,                       // Select 选中第几项
    pub select_open: bool,                   // Select 下拉是否展开
    pub date: DatePickerState,               // DatePicker 的年月与选中日期
    pub time: TimeFieldState,                // TimeField 的时刻
    pub color: Hsv,                          // ColorPicker 的 HSV 值
    pub shortcut: ShortcutRecorderState,     // ShortcutRecorder 录到的快捷键
    pub combo: ComboboxState,                // Combobox 的展开与搜索状态
    pub list_active: usize,                  // List 当前高亮第几行
    pub acc: bool,                           // Accordion 第一项是否展开
    pub collapse: bool,                      // Collapsible 是否展开
    pub table: TableState,                   // Table 的排序、列宽、选中状态
    pub pop: bool,                           // Popover 是否展开
    pub tip: bool,                           // Tooltip 是否显示
    pub hover: bool,                         // HoverCard 是否展开
    pub menu: bool,                          // Menu 是否展开
    pub dialog: bool,                        // Dialog 是否打开
    pub toast: bool,                         // Toast 是否在屏幕上
    pub date_field: DateFieldState,          // DateField 的年月日
    pub dt_field: DateTimeFieldState,        // DateTimeField 的日期 + 时刻
    pub sort: SortableState,                 // SortableList 的拖拽过程
    pub pane: PaneState,                     // SplitView 侧栏宽度
    pub tabstrip: usize,                     // TabStrip 选中的是第几个标签
    pub cmd_open: bool,                      // PopupList 是否展开
    pub chosen: String,                      // PopupList 选中的命令
    pub zoom: StageZoom,                     // ImageZoom 的缩放与平移
    pub diff: DiffState,                     // DiffView 要显示的文件差异
    pub toasts: ToastStack<ToastBody>,       // ToastStack 的通知队列
    pub aurora: Pixels,                      // 生成好的示例图，给 ImageZoom 用
    pub toast_seq: usize,                    // 手动加通知时的序号
}

impl Default for App {
    fn default() -> Self {
        App {
            tab: 0,
            name: TextEdit::new("Rune"), // 给输入框一个初始值
            notes: TextEdit::new("A textarea you can actually type in."),
            search: TextEdit::new(""), // 搜索框初始为空
            code: TextEdit::new("fn main() {\n    println!(\"hello, rune\");\n}"),
            checked: true,     // 复选框默认勾上
            switch_on: true,   // 开关默认打开，亮色轨道才看得见
            radio: 1,          // 单选默认选中间那个
            volume: 0.45,      // 滑块默认 45%
            segment: 0,        // 分段控件默认第一段
            number: NumberFieldState::new(Some(42.0)), // 数字框默认 42
            select: 1,        // 下拉默认选第二项
            select_open: false, // 下拉默认收起
            date: DatePickerState::new(None), // 日期选择器默认没选日期
            time: TimeFieldState::new(None),  // 时间框默认空
            color: Hsv { h: 212.0, s: 0.68, v: 0.95 }, // 默认一个蓝色
            shortcut: ShortcutRecorderState::new(None), // 还没录快捷键
            combo: ComboboxState::default(), // 组合框默认收起
            list_active: 1,   // 列表默认高亮第二行
            acc: true,        // 手风琴第一项默认展开
            collapse: true,   // 折叠面板默认展开
            table: TableState::default(), // 表格状态
            pop: false, tip: false, hover: false, menu: false, dialog: false, toast: false, // 浮层默认都关着
            date_field: DateFieldState::new(None), // 日期字段默认空
            dt_field: DateTimeFieldState::new(None), // 日期时间字段默认空
            sort: SortableState::new(),  // 排序列表处于静止状态
            pane: PaneState::new(180.0), // 侧栏默认 180 宽
            tabstrip: 0,                 // 默认选中第一个标签
            cmd_open: false,             // 命令列表默认收起
            chosen: "None".into(),       // 还没选过命令
            zoom: StageZoom::default(),  // 图片从适配大小开始
            // assets/aurora.rgba 是 640x426 的裸 RGBA：省掉运行时的解码依赖
            aurora: Pixels::from_rgba(640, 426, include_bytes!("../assets/aurora.rgba").to_vec()),
            toast_seq: 0,                // 还没手动加过
            // DiffView 不负责算差异，先把两个版本的文本交给 FileDiff 对出来
            diff: DiffState::new(vec![FileDiff::from_texts(
                "src/app.rs",
                "fn main() {\n    let window = Window::new();\n    window.run();\n}\n",
                "fn main() {\n    let window = Window::new().title(\"Rune\");\n    window.run();\n}\n",
            )]),
            // 往队列里先塞三条，展示的时候就能看到叠起来的效果
            toasts: {
                let mut q = ToastStack::default();
                for (key, title, desc) in [
                    ("saved", "Changes saved", "3 files written just now"),
                    ("sync", "Synced with remote", "Nothing to pull"),
                    ("build", "Build finished", "in 1.2s, no warnings"),
                ] {
                    q.step(ToastEvent::Shown {
                        key: key.into(),
                        options: ToastBody { title: title.into(), desc: desc.into() },
                        secs: None,   // None 表示不自动消失
                        now: 0.0,
                    });
                }
                q
            },
        }
    }
}

/// 一块样张卡片：小标题 + 组件本身
pub fn panel(k: &Kit, title: &str, body: El) -> El {
    col()
        .w(360.0) // 两列布局下每块固定宽度，保证对齐
        .gap(10.0)
        .padding(14.0)
        .fill(k.c.layer_01) // 卡片底色
        .radius(k.radius.md) // 圆角
        .border(1.0, k.c.border_muted) // 细边框
        .child(text(title).font(k.ty.small_medium).color(k.c.text_muted)) // 组件名
        .child(body) // 组件本体
}

/// 一块横跨整行的样张卡片
pub fn panel_wide(k: &Kit, title: &str, body: El) -> El {
    col()
        .w_full() // 占满整个内容宽度
        .gap(10.0)
        .padding(14.0)
        .fill(k.c.layer_01)
        .radius(k.radius.md)
        .border(1.0, k.c.border_muted)
        .child(text(title).font(k.ty.small_medium).color(k.c.text_muted))
        .child(body)
}

/// 把两块样张并排
pub fn pair(left: El, right: El) -> El {
    // 默认 align-items 是 stretch，左右两块会自动等高
    row().w_full().gap(16.0).child(left).child(right)
}

/// 左边导航里的一行
fn tab_row(k: &Kit, i: usize, active: bool) -> El {
    let ink = if active { k.c.text_base } else { k.c.text_muted }; // 选中项文字更亮
    row()
        .key(format!("tab-{i}"))
        .w_full() // 占满导航宽度
        .h(32.0) // 每行 32 点
        .px(10.0) // 左右留白
        .center_y() // 文字垂直居中
        .radius(k.radius.sm) // 小圆角
        .fill(if active { k.c.layer_02 } else { k.c.bg_deep }) // 选中时换底色
        .child(text(TABS[i]).font(k.ty.ui_medium).color(ink).grow(1.0)) // 分类名
        .on_press(move |a: &mut App| a.tab = i) // 点击切换分类
}

/// 右侧内容区的标题行：分类名 + 一句说明
fn heading(k: &Kit, i: usize) -> El {
    row()
        .w_full()
        .justify_between()
        .center_y()
        .child(text(TABS[i]).font(type_::TITLE).color(k.c.text_base))
        .child(text(TAB_NOTES[i]).font(type_::LABEL).color(k.c.text_faint))
}

/// 视图：左导航 + 右内容
fn view(a: &App, _: &mut Cx<App>) -> El {
    let t = tok::theme(false); // 浅色底
    let k = Kit::neutral(false); // 浅色组件令牌

    // 左导航：品牌名 + 七个分类
    let mut rail = col()
        .w(196.0)
        .h_full()
        .padding(14.0)
        .gap(4.0)
        .fill(k.c.bg_deep)
        .child(
            col()
                .gap(2.0)
                .px(10.0)
                .pb(12.0)
                .child(text("rune-kit").font(type_::TITLE).color(k.c.text_base))
                .child(text("component gallery").font(k.ty.small).color(k.c.text_faint)),
        );
    for i in 0..TABS.len() {
        rail = rail.child(tab_row(&k, i, a.tab == i)); // 逐个加分类行
    }

    // 右内容：标题 + 可滚动的样张区
    // 浮层类组件不画在自己的盒子里，而是把内容收进 layer，最后挂到根节点
    let mut layer = Vec::new();
    let body = match a.tab {
        0 => sections::inputs(a, &k, &mut layer),
        1 => sections::buttons(a, &k, &mut layer),
        2 => sections::display(a, &k, &mut layer),
        3 => sections::overlays(a, &k, &mut layer),
        4 => sections::feedback(a, &k, &mut layer),
        5 => sections::rich(a, &k, &mut layer),
        _ => sections::shell(a, &k, &mut layer),
    };
    let content = col()
        .key("content")
        .grow(1.0) // 占满导航之外的空间
        .min_h(0.0) // 允许被压缩，滚动条才有意义
        .gap(18.0)
        .padding(24.0)
        .scroll(ScrollSpec::default()) // 内容超出窗口时可滚动
        .child(heading(&k, a.tab))
        .child(body);

    // 主体先排好，再把浮层内容叠到最上层
    rune_kit::root(row().w_full().h_full().fill(t.bg).child(rail).child(content), layer)
}

fn main() {
    rune::run(AppSpec::<App> {
        // 给每个分类配一个场景，方便无头截图：`--scene inputs` 等
        scenes: &[
            ("inputs", |a: &mut App| a.tab = 0),
            ("buttons", |a: &mut App| a.tab = 1),
            ("display", |a: &mut App| a.tab = 2),
            ("overlays", |a: &mut App| {
                a.tab = 3;
                // 一次性把几个非模态浮层打开，截图里能同时看到它们
                a.pop = true;
                a.tip = true;
                a.hover = true;
                a.menu = true;
                a.toast = true;
            }),
            ("dialog", |a: &mut App| {
                a.tab = 3; // 对话框是模态的，单独一个场景
                a.dialog = true;
            }),
            ("feedback", |a: &mut App| a.tab = 4),
            ("rich", |a: &mut App| a.tab = 5),
            ("shell", |a: &mut App| a.tab = 6),
        ],
        ..AppSpec::new("rune-kit components", (1000.0, 660.0), App::default, view)
    });
}
