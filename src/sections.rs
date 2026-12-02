//! 每个分类的样张。这里只摆组件，业务状态都在 main.rs 的 App 里。

use rune::{Align, El, col, row, text};
use rune_theme_opencode::icons as ic; // 主题包里带的一套线性图标
use rune_kit::{
    Checkbox, ColorPicker, Combobox, ComboboxOption, DatePicker, Field, Kit, NumberField, RadioGroup,
    RadioItem, SegmentedControl, Select, SelectAppearance, ShortcutRecorder, Slider, Switch, TextArea, TextInput,
    TimeField,
};

use crate::{App, pair, panel, panel_wide};

/// Inputs：文本、开关、滑块、分段、单选
pub fn inputs(a: &App, k: &Kit, layer: &mut Vec<El>) -> El {
    // 第一行：有值的输入框 + 带标签的 Field 外壳
    let input = panel(
        k,
        "TextInput",
        row()
            .w_full()
            .child(
                TextInput::new(&a.name)
                    .placeholder("Type here…")
                    .width(None)
                    .on_edit(|a: &mut App| &mut a.name)
                    .build(k),
            ),
    );
    let field = panel(
        k,
        "Field",
        Field::new()
            .label("Email")
            .control(TextInput::new(&a.name).placeholder("you@example.com").width(None).build(k))
            .build(k),
    );

    // 第二行：三种状态 + 多行文本
    let states = panel(
        k,
        "TextInput states",
        col()
            .w_full()
            .gap(8.0)
            .child(TextInput::new(&a.name).placeholder("Default").width(None).build(k))
            .child(TextInput::new(&a.name).placeholder("Invalid").invalid(true).width(None).build(k))
            .child(TextInput::new(&a.name).placeholder("Disabled").disabled(true).width(None).build(k)),
    );
    let area = panel(
        k,
        "TextArea",
        TextArea::new(&a.notes)
            .rows(4) // 四行高
            .placeholder("Write something…")
            .width(None)
            .on_edit(|a: &mut App| &mut a.notes)
            .build(k),
    );

    // 第三行：复选框 + 开关
    let check = panel(
        k,
        "Checkbox",
        Checkbox::new(a.checked)
            .label("Remember me")
            .on_toggle(|a: &mut App| a.checked = !a.checked)
            .build(k),
    );
    let switch = panel(
        k,
        "Switch",
        Switch::new(a.switch_on)
            .label("Notifications")
            .on_toggle(|a: &mut App| a.switch_on = !a.switch_on)
            .build(k),
    );

    // 第四行：单选组 + 分段控件
    let radio = panel(
        k,
        "RadioGroup",
        RadioGroup::new()
            .item(RadioItem::new("Starter", a.radio == 0).on_select(|a: &mut App| a.radio = 0))
            .item(RadioItem::new("Pro", a.radio == 1).on_select(|a: &mut App| a.radio = 1))
            .item(RadioItem::new("Team", a.radio == 2).on_select(|a: &mut App| a.radio = 2))
            .build(k),
    );
    let segment = panel(
        k,
        "SegmentedControl",
        SegmentedControl::new(&["Day", "Week", "Month"], Some(a.segment))
            .on_pick(|a: &mut App, i, _| a.segment = i) // 点哪段选哪段
            .build(k),
    );

    // 第五行：滑块单独一条，宽度铺满
    let slider = panel_wide(
        k,
        "Slider",
        row().w_full().child(
            Slider::new("volume", a.volume)
                .label("Volume")
                .value_text(format!("{}%", (a.volume * 100.0).round() as i32)) // 右侧数值
                .on_change(|a: &mut App, v, _| a.volume = v) // 拖动时写回
                .build(k),
        ),
    );

    // 第六行：数字框 + 颜色
    let number = panel(
        k,
        "NumberField",
        NumberField::new(&a.number)
            .label("Quantity")
            .range(0.0..=100.0) // 允许范围
            .stepper(true) // 显示加减按钮
            .on_edit(|a: &mut App| &mut a.number) // 编辑写回状态
            .build(k),
    );
    let color = panel(k, "ColorPicker", ColorPicker::new(a.color).label("Accent").build(k));

    // 第七行：下拉选择 + 组合框
    let plans = ["Starter", "Pro", "Team"]; // 三个选项
    let select = panel(
        k,
        "Select",
        Select::new("plan", &plans)
            .appearance(SelectAppearance::Field) // 字段样式，跟输入框对齐
            .current(Some(plans[a.select])) // 当前选项
            .open(a.select_open) // 展开状态由 App 决定
            .on_toggle(|a: &mut App| a.select_open = !a.select_open) // 点触发器翻转
            .on_close(|a: &mut App| a.select_open = false) // 点外面或 Esc 收起
            .on_choose(|a: &mut App, value, _| {
                // 选中后记住下标并收起
                a.select = match value {
                    "Starter" => 0,
                    "Pro" => 1,
                    _ => 2,
                };
                a.select_open = false;
            })
            .build(k, layer),
    );
    let editors = [
        ComboboxOption::new("rust", "Rust"),
        ComboboxOption::new("swift", "Swift"),
        ComboboxOption::new("kotlin", "Kotlin"),
    ];
    let combo = panel(
        k,
        "Combobox",
        Combobox::new("editor", &a.combo, &editors, |a: &mut App| &mut a.combo)
            .label("Editor") // 无障碍名称
            .current(Some("rust")) // 当前选中项
            .build(k, layer),
    );

    // 第八行：日期 + 时间
    let date = panel(k, "DatePicker", DatePicker::new(&a.date).label("Due date").build(k));
    let time = panel(k, "TimeField", TimeField::new(&a.time).label("Start time").build(k));

    // 第九行：快捷键录制器横跨整行
    let shortcut = panel_wide(
        k,
        "ShortcutRecorder",
        row().w_full().child(
            ShortcutRecorder::new("shortcut", &a.shortcut, |a: &mut App| &mut a.shortcut)
                .label("Toggle window")
                .width(220.0)
                .build(k),
        ),
    );

    col()
        .w_full()
        .gap(16.0)
        .child(pair(input, field))
        .child(pair(states, area))
        .child(pair(check, switch))
        .child(pair(radio, segment))
        .child(slider)
        .child(pair(number, color))
        .child(pair(select, combo))
        .child(pair(date, time))
        .child(shortcut)
}

pub fn buttons(_: &App, k: &Kit, _: &mut Vec<El>) -> El {
    use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant};

    // 变体：一排三个，凑成四行
    let variants = panel(
        k,
        "Button variant",
        col()
            .gap(8.0)
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("Neutral").build(k))
                    .child(Button::new("Danger").variant(ButtonVariant::Danger).build(k))
                    .child(Button::new("Warning").variant(ButtonVariant::Warning).build(k)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("Contrast").variant(ButtonVariant::Contrast).build(k))
                    .child(Button::new("Submit").variant(ButtonVariant::Submit).build(k))
                    .child(Button::new("Outline").variant(ButtonVariant::Outline).build(k)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("Ghost").variant(ButtonVariant::Ghost).build(k))
                    .child(Button::new("Muted").variant(ButtonVariant::GhostMuted).build(k))
                    .child(Button::new("Faint").variant(ButtonVariant::GhostFaint).build(k)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("Loading").variant(ButtonVariant::Loading).build(k))
                    .child(Button::new("Disabled").disabled(true).build(k)),
            ),
    );

    // 尺寸：从小到大
    let sizes = panel(
        k,
        "ControlSize",
        col()
            .gap(8.0)
            .child(row().gap(8.0).child(Button::new("Mini").control_size(ControlSize::Mini).build(k)))
            .child(row().gap(8.0).child(Button::new("Small").control_size(ControlSize::Small).build(k)))
            .child(row().gap(8.0).child(Button::new("Regular").build(k)))
            .child(row().gap(8.0).child(Button::new("Large").control_size(ControlSize::Large).build(k)))
            .child(row().gap(8.0).child(Button::new("Extra large").control_size(ControlSize::ExtraLarge).build(k))),
    );

    // 图标按钮：带图标的普通按钮 + 五个方形按钮
    let icons = panel(
        k,
        "IconButton",
        col()
            .gap(10.0)
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("New file").icon(&ic::PLUS).build(k))
                    .child(Button::new("Settings").variant(ButtonVariant::Outline).icon(&ic::SETTINGS_GEAR).build(k)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(IconButton::new(&ic::PLUS).build(k))
                    .child(IconButton::new(&ic::MAGNIFYING_GLASS).variant(IconButtonVariant::Contrast).build(k))
                    .child(IconButton::new(&ic::EDIT).variant(IconButtonVariant::Submit).build(k))
                    .child(IconButton::new(&ic::TRASH).variant(IconButtonVariant::Ghost).build(k))
                    .child(IconButton::new(&ic::CLOSE).variant(IconButtonVariant::GhostMuted).build(k)),
            ),
    );

    // 快捷键提示：按钮右边画出组合键
    let shortcuts = panel(
        k,
        "Shortcut hint",
        col()
            .gap(8.0)
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("Save").shortcut("cmd+s").show_shortcut().build(k))
                    .child(Button::new("Run").variant(ButtonVariant::Submit).shortcut("cmd+enter").show_shortcut().build(k)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("Retry").variant(ButtonVariant::Warning).shortcut("cmd+r").show_shortcut().build(k))
                    .child(Button::new("Close").variant(ButtonVariant::Ghost).shortcut("esc").show_shortcut().build(k)),
            ),
    );

    col()
        .w_full()
        .gap(16.0)
        .child(pair(variants, sizes))
        .child(pair(icons, shortcuts))
}

pub fn display(a: &App, k: &Kit, _: &mut Vec<El>) -> El {
    use rune_kit::{
        Accordion, AccordionItem, Badge, BadgeVariant, Button, ButtonVariant, Card, Cell, Collapsible, Divider, Keybind,
        List, ListItem, RollingText, Table, TableColumn,
    };

    // Card：左边一条强调色，配标题、描述、动作和正文
    let card = panel(
        k,
        "Card",
        Card::new()
            .accent(k.c.text_accent)
            .title("Deployment", Some(&ic::SERVER))
            .description("All checks passed. Ready to ship.")
            .child(text("Build #128 · main").font(k.ty.small).color(k.c.text_faint))
            .action(Button::new("Open").variant(ButtonVariant::Outline).build(k))
            .build(k),
    );

    // 小件：徽章、分隔线、快捷键
    let bits = panel(
        k,
        "Badge / Divider / Keybind",
        col()
            .gap(12.0)
            .child(
                row()
                    .gap(6.0)
                    .child(Badge::new("New").build(k))
                    .child(Badge::new("Beta").variant(BadgeVariant::Subtle).build(k))
                    .child(Badge::new("Error").variant(BadgeVariant::Accent).build(k))
                    .child(Badge::new("Done").variant(BadgeVariant::Subtle).build(k)),
            )
            .child(Divider::horizontal().build(k))
            .child(
                row()
                    .gap(10.0)
                    .child(Keybind::new(&["⌘", "K"]).build(k))
                    .child(Keybind::new(&["⌘", "⇧", "P"]).build(k))
                    .child(Keybind::new(&["Esc"]).build(k)),
            ),
    );

    // List：带搜索框和三行条目
    let list = panel(
        k,
        "List",
        List::new()
            .search(&a.search, "Filter files")
            .on_search_edit(|a: &mut App| &mut a.search)
            .active(Some(a.list_active))
            .item(ListItem::new("src/main.rs").on_select(|a: &mut App, _| a.list_active = 0))
            .item(ListItem::new("src/sections.rs").on_select(|a: &mut App, _| a.list_active = 1))
            .item(ListItem::new("Cargo.toml").on_select(|a: &mut App, _| a.list_active = 2))
            .build(k),
    );

    // Accordion：两项，第一项可展开
    let accordion = panel(
        k,
        "Accordion",
        Accordion::new()
            .item(
                AccordionItem::new("Keyboard shortcuts")
                    .expanded(a.acc)
                    .on_toggle(|a: &mut App| a.acc = !a.acc)
                    .child(row().h(36.0).py(8.0).child(text("⌘K opens search, ⌘S saves.").font(k.ty.small).color(k.c.text_muted))),
            )
            .item(
                AccordionItem::new("Appearance")
                    .child(row().h(36.0).py(8.0).child(text("Theme and font settings live here.").font(k.ty.small).color(k.c.text_muted))),
            )
            .build(k),
    );

    // Collapsible：可折叠的一段
    let collapsible = panel(
        k,
        "Collapsible",
        Collapsible::new("Advanced options", a.collapse)
            .on_toggle(|a: &mut App| a.collapse = !a.collapse)
            .child(text("Only shown when expanded.").font(k.ty.small).color(k.c.text_muted))
            .build(k),
    );

    // RollingText：数字变化时滚动
    let rolling = panel(
        k,
        "RollingText",
        row()
            .gap(8.0)
            .child(RollingText::new("count", "1,284").font(k.ty.body_medium).build(k))
            .child(text("requests").font(k.ty.small).color(k.c.text_faint)),
    );

    // Table：四行三列，表头可点排序
    let ok = k.c.success.fg; // 先取出颜色（Copy），闭包才能 'static
    let table = panel_wide(
        k,
        "Table",
        Table::new(
            |a: &App| &a.table,             // 只读访问表格状态
            |a: &mut App| &mut a.table,     // 可写访问（排序、列宽）
            |_: &App| 4usize,               // 四行数据
            |_: &App, i: usize| std::borrow::Cow::Owned(format!("row-{i}")), // 行 id
        )
            .name("Builds")
            .column(TableColumn::new("id", "#").width(52.0).align(Align::End).resizable(false))
            .column(TableColumn::new("branch", "Branch").flex(1.0).min(140.0).sortable())
            .column(TableColumn::new("status", "Status").width(96.0).sortable())
            .cell(move |_, i, col| match col {
                "id" => Cell::text(format!("{}", i + 1)).mono().muted(),
                "status" => Cell::text("passed").color(ok),
                _ => Cell::text(["main", "release", "feat/ui"][i % 3]),
            })
            .build(a, k)
            .h(200.0), // 表格根节点要显式高度，虚拟行才有窗口可排
    );

    col()
        .w_full()
        .gap(16.0)
        .child(pair(card, bits))
        .child(pair(list, accordion))
        .child(pair(collapsible, rolling))
        .child(table)
}

pub fn overlays(a: &App, k: &Kit, layer: &mut Vec<El>) -> El {
    use rune_kit::{
        Button, ButtonVariant, Dialog, HoverCard, Keybind, Menu, MenuItem, Popover, Toast, ToastRegion, Tooltip,
    };

    // Popover：触发器 + 一块自定义面板
    let popover = panel(
        k,
        "Popover",
        Popover::new("popover")
            .trigger(
                Button::new("Open popover")
                    .variant(ButtonVariant::Outline)
                    .on_press(|a: &mut App| a.pop = !a.pop) // 点一下开/关
                    .build(k),
            )
            .child(text("Any element can live here.").font(k.ty.small).color(k.c.text_base))
            .child(text("Anchored to its trigger.").font(k.ty.small).color(k.c.text_faint))
            .open(a.pop)
            .on_close(|a: &mut App| a.pop = false) // 点外面或 Esc 收起
            .build(k, layer),
    );

    // Tooltip：文字提示，带一行快捷键
    let tooltip = panel(
        k,
        "Tooltip",
        Tooltip::new("tooltip")
            .trigger(
                Button::new("Hover me")
                    .variant(ButtonVariant::Ghost)
                    .on_press(|a: &mut App| a.tip = !a.tip)
                    .build(k),
            )
            .text(k, "Saves the current file")
            .child(Keybind::new(&["⌘", "S"]).build(k))
            .open(a.tip)
            .build(k, layer),
    );

    // HoverCard：比 Tooltip 更重的内容卡
    let hover = panel(
        k,
        "HoverCard",
        HoverCard::new("hover")
            .trigger(
                Button::new("Hover card")
                    .variant(ButtonVariant::Ghost)
                    .on_press(|a: &mut App| a.hover = !a.hover)
                    .build(k),
            )
            .child(text("Preview").font(k.ty.body_medium).color(k.c.text_base))
            .child(text("A richer surface than a tooltip.").font(k.ty.small).color(k.c.text_faint))
            .open(a.hover)
            .build(k, layer),
    );

    // Menu：一组可选项，中间带分隔线
    let menu = panel(
        k,
        "Menu",
        Menu::new("menu")
            .trigger(
                Button::new("Open menu")
                    .on_press(|a: &mut App| a.menu = !a.menu)
                    .build(k),
            )
            .item(MenuItem::new("New file"))
            .item(MenuItem::new("Open file"))
            .item(MenuItem::new("Save").on_select(|a: &mut App| a.menu = false))
            .separator()
            .item(MenuItem::new("Print").disabled(true))
            .open(a.menu)
            .on_close(|a: &mut App| a.menu = false)
            .build(k, layer),
    );

    // Dialog：模态面板，打开时盖住整页
    let dialog_panel = panel(
        k,
        "Dialog",
        row().w_full().child(
            Button::new("Open dialog")
                .variant(ButtonVariant::Contrast)
                .on_press(|a: &mut App| a.dialog = true)
                .build(k),
        ),
    );
    // 对话框内容：一段说明 + 右下角两个动作按钮（每块都自带 padding，fit 时才不贴边）
    let dialog_body = col()
        .w_full()
        .gap(8.0)
        .child(row().w_full().padding(16.0).child(
            text("All projects inside will be removed.").font(k.ty.small).color(k.c.text_muted),
        ))
        .child(row().w_full().padding(16.0).gap(8.0).justify_end()
            .child(Button::new("Cancel").variant(ButtonVariant::Ghost).on_press(|a: &mut App| a.dialog = false).build(k))
            .child(Button::new("Delete").on_press(|a: &mut App| a.dialog = false).build(k)));
    Dialog::new("dialog", "Delete workspace?")
        .description("This action cannot be undone.")
        .width(420.0)
        .fit() // 按内容高度收缩，而不是铺满整屏
        .child(dialog_body)
        .open(a.dialog)
        .on_close(|a: &mut App| a.dialog = false)
        .build(k, layer);

    // Toast：右上角浮出的通知，带两个动作
    let toast_panel = panel(
        k,
        "Toast",
        row().w_full().child(
            Button::new("Show toast")
                .variant(ButtonVariant::Outline)
                .on_press(|a: &mut App| a.toast = true)
                .build(k),
        ),
    );
    if a.toast {
        let t = Toast::new("download", "Download started")
            .description("23% · 2 min left")
            .icon(k, &ic::DOWNLOAD)
            .closable()
            .action(k, "Run in background", true, |a: &mut App, _| a.toast = false)
            .action(k, "Cancel", false, |a: &mut App, _| a.toast = false)
            .build(k);
        layer.push(ToastRegion::new().toast(t).build(k));
    }

    col()
        .w_full()
        .gap(16.0)
        .child(pair(popover, tooltip))
        .child(pair(hover, menu))
        .child(pair(dialog_panel, toast_panel))
}

pub fn feedback(_: &App, k: &Kit, _: &mut Vec<El>) -> El {
    use rune_kit::{Loader, Progress, ProgressCircle, Spinner};

    // Spinner：五个尺寸，右上角那种活动点阵
    let spinner = panel(
        k,
        "Spinner",
        row()
            .gap(18.0)
            .center_y()
            .child(Spinner::new().size(14.0).build(k))
            .child(Spinner::new().size(18.0).build(k))
            .child(Spinner::new().size(24.0).build(k))
            .child(Spinner::new().size(32.0).build(k))
            .child(Spinner::new().size(44.0).build(k)),
    );

    // Loader：转圈的那种
    let loader = panel(
        k,
        "Loader",
        row()
            .gap(18.0)
            .center_y()
            .child(Loader::new().size(14.0).build(k))
            .child(Loader::new().size(20.0).build(k))
            .child(Loader::new().size(28.0).build(k))
            .child(Loader::new().size(40.0).build(k)),
    );

    // Progress：有确定值和不确定值两种
    let progress = panel(
        k,
        "Progress",
        col()
            .w_full()
            .gap(16.0)
            .child(Progress::new(Some(0.62)).label("Uploading").show_value().build(k))
            .child(Progress::new(Some(0.25)).label("Indexing").show_value().build(k))
            .child(Progress::new(None).label("Waiting for network").build(k)),
    );

    // ProgressCircle：环形进度
    let circle = panel(
        k,
        "ProgressCircle",
        row()
            .gap(24.0)
            .center_y()
            .child(ProgressCircle::new(0.72).size(64.0).label("72% used").build(k))
            .child(ProgressCircle::new(0.35).size(44.0).build(k))
            .child(ProgressCircle::new(0.90).size(28.0).build(k)),
    );

    col().w_full().gap(16.0).child(pair(spinner, loader)).child(pair(progress, circle))
}

pub fn rich(a: &App, k: &Kit, _: &mut Vec<El>) -> El {
    use rune_kit::{BarChart, CodeEditor, LineChart, Markdown};

    // CodeEditor：带行号、语法高亮，能直接编辑
    let code = panel(
        k,
        "CodeEditor",
        CodeEditor::new(&a.code)
            .language("rust") // 选语法
            .rows(9) // 九行高
            .width(None) // 跟着卡片宽度
            .on_edit(|a: &mut App| &mut a.code)
            .build(k),
    );

    // Markdown：标题、列表、行内代码、引用一次看完
    let md = panel(
        k,
        "Markdown",
        Markdown::new(
            "# Rune\n\nA GPU-native UI framework in **Rust**.\n\n- layout, text and input in one tree\n- `Element` is just data\n\n> Rendered straight into quads.",
        )
        .build(k),
    );

    // BarChart：五个柱子的周请求量
    let bars = panel(
        k,
        "BarChart",
        BarChart::new("bars")
            .label("Requests per day")
            .bars([("Mon", 32.0), ("Tue", 44.0), ("Wed", 38.0), ("Thu", 56.0), ("Fri", 61.0)])
            .height(140.0)
            .build(k),
    );

    // LineChart：两条曲线的延迟
    let lines = panel(
        k,
        "LineChart",
        LineChart::new("lines")
            .label("Latency (ms)")
            .labels(["0", "1", "2", "3", "4", "5"])
            .series("p50", vec![18.0, 22.0, 19.0, 24.0, 21.0, 20.0])
            .series("p99", vec![44.0, 51.0, 47.0, 62.0, 55.0, 58.0])
            .height(140.0)
            .build(k),
    );

    col().w_full().gap(16.0).child(pair(code, md)).child(pair(bars, lines))
}

pub fn shell(_: &App, k: &Kit, _: &mut Vec<El>) -> El {
    use rune_kit::{Button, IconButton, IconButtonVariant, Sidebar, SidebarRow, SidebarSection, SplitPane, Toolbar};

    // Toolbar：页面顶部一条真实的应用工具条（有标题、图标和右侧按钮）
    let toolbar = Toolbar::new()
        .leading(IconButton::new(&ic::SETTINGS_GEAR).variant(IconButtonVariant::Ghost).build(k))
        .title("Projects")
        .trailing(Button::new("New").icon(&ic::PLUS).build(k))
        .build(k);

    // Sidebar：一个 220 宽的文件树
    let sidebar = panel(
        k,
        "Sidebar",
        col().w(220.0).h(210.0).child(
            Sidebar::new()
                .header(text("Workspace").font(k.ty.small_medium).color(k.c.text_muted))
                .section(
                    SidebarSection::new("Files")
                        .count(3)
                        .row(SidebarRow::new("main.rs").icon(&ic::CODE).build(k))
                        .row(SidebarRow::new("sections.rs").icon(&ic::CODE).build(k))
                        .row(SidebarRow::new("Cargo.toml").icon(&ic::FILE_DOCUMENT).build(k)),
                )
                .footer(text("2 changes").font(k.ty.small).color(k.c.text_faint))
                .build(k),
        ),
    );

    // SplitPane：中间一条可拖动的分隔线，左右各放一块内容
    let panes = SplitPane::horizontal(
            0.45, // 左侧初始占比
            col()
                .w_full()
                .h(130.0)
                .padding(12.0)
                .fill(k.c.layer_02)
                .child(text("Editor").font(k.ty.small).color(k.c.text_muted)),
            col()
                .w_full()
                .h(130.0)
                .padding(12.0)
                .child(text("Preview").font(k.ty.small).color(k.c.text_faint)),
        )
        .min_sizes(80.0, 80.0) // 两侧最小宽度
        .build(k);
    // 分隔面板会吃满父容器：套一层固定高度的裁剪盒，才不会把卡片撑破
    let panes = col().w_full().h(150.0).clip_soft(0.0).child(panes);
    let pane = panel(
        k,
        "SplitPane",
        col()
            .w_full()
            .gap(10.0)
            .child(panes)
            .child(text("Drag the divider · 45 / 55").font(k.ty.small).color(k.c.text_faint)),
    );

    col().w_full().gap(16.0).child(toolbar).child(pair(sidebar, pane))
}
