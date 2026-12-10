# 更新日志

记录 PdfCraft 自用 fork 的变更。本分支以 **v0.22.0** 为基线（`my-patches-0.22`），版本号保持 0.22，以日期后缀区分每天的改动（`0.22-YYYY-MM-DD`）。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，使用中文。

> 0.23 分支的对应变更见 `my-patches` 分支的 CHANGELOG.md。

## [0.22-2026-12-10]

### 新增

**PDF 编辑中文支持（思源黑体）**

- **内嵌 Noto Sans CJK SC**：加入 native 构建 CJK 嵌入白名单（16 MiB 上限内，二进制 +15.7 MB），与霞鹜文楷并存。
- **编辑已有段落**：字体菜单新增 Noto Sans CJK SC 固定入口（此前被上游字体嵌入政策的家族黑名单 + Adobe 版权检查双重拦截），选中后整段以该字体重写。
- **新增文本框**：字体菜单四项——Noto Sans CJK SC / Helvetica / Times / Courier；选中 Noto 后整框（含英文）以思源黑体绘制，不选时输入中文自动走思源黑体。
- **新增文本中文管线**：AddedText 绘制路径新增 Han 脚本（复用泰文 Type 3 轮廓机制）：中文此前被 undrawable 校验直接拒绝，现可输入，Type 3 轮廓 + ToUnicode（可复制可搜索），逐字换行含标点禁则。
- **新增文本行距**：AddedText 新增 `leading` 字段（默认 1.2 单倍），格式面板行距下拉对新增文本开放（预设 1.0–3.0，对齐 Acrobat），写入 `Leading` 键持久化；段落间距仍为文本编辑器专属。

### 变更

**字体嵌入政策放开（本地自用）**

- `validate_document_input` 移除 Source Han / Noto CJK 家族名黑名单与 Adobe 版权 fail-closed 检查，思源系字体可经「Installed fonts…」「Load font…」嵌入 PDF；许可证声明校验保留（OFL/Apache 等）。

### 修复

- **Noto 盒子字体持久化**：AddedText 新增 `face` 字段，写入 `Face` 键并在打开时回读，选思源黑体的文本框保存重开、重排后字体保持。
- **字体菜单单高亮**：选 Noto Sans CJK SC 时标准字体不再同时高亮（face 与字族高亮互斥，任何时刻仅一项）。
- **打包模型缓存**：`packaging/env.sh` 的 `stage_models` 优先使用本地 `assets/models/` 缓存，只补缺失文件，不再每次打包依赖 creativecommons.org 在线下载。

## [0.22-2026-12-09]

### 变更

**模式条视图控件簇（接 12-08，五组调为六组）**

- **组内顺序对调**：页面导航改为 `[▲ 上一页][▼ 下一页][页码/总数]`（页码框靠右），缩放组改为 `[−][＋][缩放%]`（百分比框靠右）。
- **选择/抓手加入簇**：页面导航与缩放之间新增 Select（`mouse-pointer-2`）/ Hand（`hand`）两个按钮，点击直接改 `app.quick_tool`（字段借用与 `views` 互不相交，无需延迟执行）；tooltip 复用热栏 `Select (V)` / `Hand (H)` 现有 key。簇变六组（选择/抓手算一组 66 pt），省略号收纳顺序同步为：旋转 → 单双页 → 适合 → 缩放 → 选择/抓手 → 页面导航。
- **总数字号**：页码组的总数从 11 pt regular 提到 **12 pt medium**，颜色用正常文字色（12-10 改：不再弱化灰）。rail 的总数维持 11 pt regular 不变。

**快捷栏**

- **[选择][抓手] 换成 [撤销][重做]**：图标 `undo-2` / `redo-2`，走命令通道 `app.execute("edit.undo" / "edit.redo")`，可用性由 `command_enabled` 判定（无可撤销历史时按钮禁用）。选择/抓手仍在模式条簇里。

**导航栏（rail）**

- **删除 [表单域]、[图层]** 两项（`has_fields` / `has_layers` 判定一并移除）。
- **[页面缩略图] 后新增 [组织页面]**：组织页面是工作区而非右栏面板，rail 项类型改为本地 `RailTarget` 枚举（`Panel(RightPanel)` / `Organize`），点击经 `app.select_tool("organize")` 打开工具面板 + 页面网格，与工具卡同款路径。图标 `layout-grid`，label 用 catalog 现成 key，无新翻译。

### 修复

**it 测试套件修复（两提交）**

- **恢复编译**（`a246cf21d`）：12-08 的上游移植提交引用了 fork 缺失的测试 helper（`popup_rect` / `thumbnail_in_view` / `Harness::execute`），整个 it 套件编译失败。补齐 helper（按 fork API 适配），`h.execute` 改为 fork 的 `state_mut().execute`。
- **适配 fork 行为**（`34e35cc58`）：19 个因 fork UI 演进而过期的测试改为断言当前行为——上游移植断言回退 5 个（Save 按钮、tab 条焦点/拖拽语义、组织页面按钮标签、弹窗关闭按钮查询）；模式条改版适配 14 个（页码/缩放字段断言改为模式条簇布局、rail 同名「组织页面」项用位置排除、Read 模式探针改用快捷栏 Redo、rail 滚动锚点从页码框改为停靠按钮、Page display 选项经 View 菜单执行、卡片 Undo 按可点击 Label 区分快捷栏按钮、HideWindowUI 探针改用 rail 停靠按钮）。
- **顺带发现**：`97f2a262e`「锁文件」提交实际混入了 #7404 的 clipboard.rs/engine/xfdf 代码（`let current` / `in_place` 绑定与 `comment_pages`），与 `e07d91250` 各占一半，两者合起来才是完整修复；功能无缺，仅提交边界不干净。

**已知预存失败（20 个 it 测试 + 1 个 lib 测试，分支演进遗留，非今日引入）**

以下测试在 fork 迁移基线提交（`e93f93a80`）上即失败，按组记录待后续处理：

- `viewer::page_label_input_*` ×8：fork 页码框只按物理页号跳转（不再匹配文档页码标签），页码输入焦点行为与上游测试预期不符。
- `links::*` ×3 与 `ui::the_integrated_title_bar_*` ×2：fork 品牌改名（无 Discord / ArtCraft 社区卡）与 macOS 红绿灯标题栏集成差异。
- `viewer_prefs::` 相关已随本次适配修复；剩余为 `ui::tabs_shrink_*`、`view::long_view_menu_*`、`viewer::layouts_fit_height_*`、`reload::a_watched_label_*`、`control::navigation_history_*`、`comments::the_selection_bar_*`（选择栏越界）、`editing::a_custom_property_*`（egui fonts panic，字体链差异）。
- lib 测试 `every_menu_command_is_listed_once` 199/200：菜单清单少列一个命令。

### 暂不移植

**OCR 系列（feat `c0e504103` + 6 个 fix，12-04~08）**

评估后决定暂不移植：该组实现「OCR 模型 add-on 文件夹发现」（#9300 step 1），只提供模型的安装/发现/校验与 CLI/MCP 枚举；「更换模型/引擎」是 step 2（上游 PR #9436，尚未合入 main），fork 无此需求，单独移植 step 1 功能价值有限，故搁置。若日后需要，依赖链为 feat `c0e504103`（新增 `crates/ocr/src/addon_manifest.rs`、`automation/src/ocr_models.rs` 与 fuzz target）→ 6 个 fix（`c9589611b`、`1e69cd964`、`6747deccb` 等）→ PR #9436。

## [0.22-2026-12-08]

### 新增

**模式条视图控件簇（Acrobat More options 方式）**

- **五组视图控件常驻模式条左段**：`[页面导航][缩放][适合页面/宽度][单双页][旋转]`，紧跟模式标签；行尾保留弹性空隙 + 搜索 + ⓘ 保存 打印。页面导航为 `[页码框/总数][▼][▶]`，缩放为 `[−][%][＋]`；单双页是**纯切换按钮**（页面显示弹出菜单从模式条移除，仍在 View 菜单和 rail 里）。
- **四级收纳（纯函数判定，同一宽度永远同一布局，无抖动）**：窗口变窄时——① 搜索框变图标；② 模式标签折叠成 chevron 菜单（省回 ~250 pt）；③ 六/五组控件从右向左逐个隐入省略号菜单；④ 极窄时只剩「折叠模式 + ••• + 右侧组」（约 360 pt 以上不重叠）。宽度估算对齐实际渲染（组间距 6 pt、簇前置 10 pt、省略号 36 pt、搜索与右侧组之间 12 pt），「••• 快靠近搜索图标就折叠」的判定不迟到。
- **省略号菜单完整可用**：被隐藏的组在菜单里照常可操作（页码输入、缩放输入、旋转、页面显示菜单都保留），隐藏只是收纳不是降级。
- **rail 让位**：模式条常驻承载视图控件后，rail 底部只剩「切换导航栏停靠」一个按钮；HideToolbar（工具栏隐藏）时 rail 恢复全部视图控件，不会出现两边都够不着的死角。
- **快捷栏联动**（当日版本）：页面导航组曾随快捷栏显隐（阅读视图出现/快捷栏隐藏），次日按反馈撤销为常驻。
- **rail 单页/双页切换**：旋转与「适合页面/宽度」之间的纯切换按钮（后被模式条簇取代移除）。

**汉化补全**

- **craft-i18n 仓库内嵌**：`craft-i18n/` 目录整体 vendor（411 文件，含此前的本地中文补充），0.22 旧 craft-i18n rev 缺失的翻译即刻可用。
- **zh-hans/pdfcraft.tsv 补译 89 条**：0.22 独有的缺译按现有术语表对齐（工件/二值化/重新识别（OCR）/优化/工具栏等，hotbar 译「快捷栏」），全应用 1774 个 `tl!` key 对 zh-hans 目录 100% 覆盖。
- **package.sh 读取内嵌翻译**：新增 `CRAFT_I18N_DIR` export（尊重外部已有值），打包产物自动带中文。

### 修复

**简体中文显示缺字（关键）**

- **根因是字体而非翻译**：未设 `CRAFT_FONTS_DIR` 时 `crates/fonts/build.rs` 静默嵌入空字体表（构建无警告）；界面只剩 craft-ui 内嵌的 Noto Sans TC UI（繁体）+ BIZ UDPGothic（日文），简体专用字（欢/荐/扫/离/账/踪…）全部缺失。
- **系统字体兜底在 macOS 26 失效**：运行时兜底按候选序第一个命中 `PingFangUI.ttc`（探测字在其 cmap 中，加载"成功"），但实测其轮廓表是 Apple 私有格式（`cidg`/`hvgl` + fvar，无 `glyf`、无标准 CFF），ab_glyph 画不出任何轮廓 → 每字渲染成空白；排在其后的 Hiragino Sans GB（CFF）与 STHeiti（TrueType）永远轮不到。
- **修复**：craft-fonts checkout 恢复到仓库根（`.gitignore` 忽略，SHA-256 全部校验），package.sh 新增 `CRAFT_FONTS_DIR` export；LXGW WenKai Lite v1.530（TrueType，简体全覆盖）随构建嵌入，DMG 51M → 78M。

**上游修复移植（26 个）**

- **整 PR 三个**：#5986（redact 涂黑净化，+168 行 + 测试）、#5978（engine pictures）、#5964（automation paths/a11y/assemble；`paths::unused()` 改返回 `Result`，调用方同步）。
- **单提交零冲突 23 个**：js 字段赋值走 Format 脚本回显、重复子表单 `_name`、organize 间接页标签样式与删除页书签、redact Sanitize 清除页面缩略图、fsType 嵌入位、xfa 无单位度量、print 表单内图像尺寸、edit Form artwork BBox、platform 标记 zone 不创建缺失文件、ui 文档脚本提示、measure 越界页码/负容差、automation Windows 单测与 XFA 报告、url 2.5.9（RUSTSEC-2026-0592）等。
- **编译门禁真抓出错误**：pipe 系列带进来的 `a11y::with_warnings` 为私有 `fn`，`dispatch.rs` 解析失败——此前一次 clippy "0 错误" 是 ANSI 颜色码造成的假阴性；改 `pub(crate)` + 补 import 修复。

### 变更

**基线迁移（fork 建立，接 12-07）**

- 提交 `e93f93a80`（迁移：图标管线/翻译/README/package.sh/rail/菜单/Read 模式等，462 文件）与 `1eed734b9`（上游修复移植，amend 含 `with_warnings` 修复）。
- 首次编译打包通过三道门禁（cargo check 四 crate / 清空重建 / 产物时间戳），字库与翻译嵌入均实证。

**模式条折叠判定修复**

- **折叠过迟 + 省略号与搜索图标重叠**：原梯子顺序为「搜索变图标 → 隐组 → 模式折叠」，全隐状态下的估算门槛过低，折叠要等到 ••• 快贴上「文档属性」才触发；且估算与渲染存在系统性偏差（组间距 8→6 pt 等未计入项），egui 的 RTL 布局超宽时向左溢出压过左段内容。修复：梯子重排为「搜索变图标 → **模式折叠** → 隐组」，估算对齐渲染。

## [0.22-2026-12-07]

### 新增

**fork 建立**

- 以 **v0.22.0** 标签为基线创建 `my-patches-0.22` 分支（原仓库先整仓备份），动机：0.23 的 UI 问题多且拥挤。本地 `main` 保持纯上游镜像，`my-patches`（0.23.2 基线）继续独立存在。

**图标管线**

- 迁移 0.23 分支的整套应用图标资产：`pdfcraft-master` 母版 + 16/24/32/48/64/128/256/512 全套 hicolor、iconset 10 档、icns、ico、PdfCraft-Document 文档图标（共 39 个文件）；`ATTRIBUTION.toml` 补齐条目（SHA-256 实测）并重生成 `ATTRIBUTION.md`。

**README 中文化**

- 全文重译 595 行中文 README（自用 fork 口径），备份上游英文版为 `README.en.md`。

### 变更

**打包**

- `packaging/macos/package.sh` 仅保留 aarch64 架构（仅 macOS Apple Silicon 自用），PdfCraft-Document.icns 进包。

**应用内移除 Discord**

- 标题栏 Discord 胶囊（文字 + 徽章 + 链接）整块删除；`controls_width` 相应缩小。README 中 Discord 相关内容一并移除。

**rail 三项（导航栏）**

- **页码组改纯物理页号**：无论文档是否有前言/补编等页码标签，一律显示并跳转物理位置（`1..=page_count`），tooltip「Page {p} of {n}」；删除文档页码标签匹配逻辑。
- **删除「上一个视图 / 下一个视图」**按钮块及 `page_position` 函数与测试；保留上一页/下一页。
- **缩放按钮竖排**：放大在上、缩小在下（rail 窄宽下的取舍）。

**菜单重排**

- 文件菜单「创建」条目（`create.blank` 移到首位）；视图菜单按 0.23 方案 C 重排：页面导览 ▸ / 页面显示 ▸ / 缩放 ▸ — 工具 ▸ / 显示隐藏 ▸ — 全屏/阅读模式 — 比较一级项 — 命令面板。0.22 缺 `view.first_page` 等命令，页面导览保持原样。

**主页社区卡片默认隐藏**

- 卡片代码保留（不删除），`community_card_closed: true` 初始隐藏，仅本次运行有效（不持久化，与上游一致）。

**模式条 Read 模式**

- 模式条末尾追加「Read mode」标签（`switch_mode` 已完整处理进入/退出的右栏恢复与编辑工具放下，无需改动）；折叠菜单特判同步简化。
- 首选项「默认工作区」模式列表重排为 `所有工具 / 编辑 / 转换 / 电子签名 / 阅读`，与模式条顺序一致。
