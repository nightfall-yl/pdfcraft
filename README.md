<p align="center">
  <a href="https://getartcraft.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/artcraft-logo-white.svg">
      <img alt="ArtCraft" src="docs/brand/artcraft-logo.svg" width="200">
    </picture>
  </a>
</p>


<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.pdfcraft.png" width="128" height="128" alt="PdfCraft 图标：红底瓷砖上的一头雕狮">
</p>

<h1 align="center">PdfCraft</h1>

<p align="center">
  <b>PDF 工作台：一个开源、现代的 PDF 阅读器与编辑器，用纯 Rust 构建。</b><br>
  在一个快速、原生的应用里阅读、整理、合并、拆分和加密 PDF，从零开始用 Rust 写就。<br>
  macOS · Windows · Linux · FreeBSD · Web
</p>

<p align="center">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-b70228?style=flat-square">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-8a011e?style=flat-square">
  <img alt="Platforms: macOS, Windows, Linux, FreeBSD, web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20web-b70228?style=flat-square">
  <img alt="No account, no telemetry" src="https://img.shields.io/badge/no%20account-no%20telemetry-8a011e?style=flat-square">
  <br>
  <a href="https://sonarcloud.io/project/overview?id=storytold_pdfcraft"><img alt="Scanned by SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="Reviewed by CodeRabbit" src="https://img.shields.io/coderabbit/prs/github/storytold/pdfcraft?style=flat-square&label=Reviewed%20by%20CodeRabbit&logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://getartcraft.com/apps/pdfcraft"><b>getartcraft.com 上的 PdfCraft</b></a> ·
  <a href="https://getartcraft.com/">ArtCraft</a> ·
  <a href="https://getartcraft.com/apps">全部 Crafting 应用</a>
</p>

<br>

<p align="center">
  <img src="docs/images/pdfcraft-viewer.png" alt="PdfCraft 打开 PdfCraft Showcase 封面页，左侧为所有工具面板，右侧为 20 条串列批注" width="100%">
  <br>
  <sub>The PdfCraft Showcase，一份 13 页的样张 PDF，打开时显示所有工具面板与串列批注。</sub>
</p>

> [!NOTE]
> **ArtCraft 是一个由各行各业创作者组成的社区。** 数字绘画、生成艺术、音乐、
> 游戏——只要你做东西，你就是我们的一员。

<p align="center">
  <a href="#亮点">亮点</a> ·
  <a href="#优雅地阅读一切文档">阅读</a> ·
  <a href="#查找选择与复制">查找</a> ·
  <a href="#像桌面卡片一样整理页面">整理</a> ·
  <a href="#合并与拆分滴水不漏">合并与拆分</a> ·
  <a href="#打开受保护文档尊重其规则">保护</a> ·
  <a href="#批注表单图层与附件">表单与图层</a> ·
  <a href="#跨平台运行数据属于你">跨平台</a> ·
  <a href="#也为-agent-而建">Agent</a> ·
  <a href="#构建方式">构建方式</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#后续规划">后续规划</a> ·
  <a href="#下载">下载</a> ·
  <a href="#crafting-应用家族">Crafting 应用</a>
</p>

---

## 社区

PdfCraft 是 [ArtCraft](https://getartcraft.com) 的一部分。获取帮助、关注开发进展：

- **网页：** [getartcraft.com/apps/pdfcraft](https://getartcraft.com/apps/pdfcraft)
- **源码：** [github.com/storytold/pdfcraft](https://github.com/storytold/pdfcraft)

`docs/brand/` 中的 ArtCraft 名称和标志是 ArtCraft 团队的商标，并非开源内容。它们只能在未修改的前提下、作为 PdfCraft 的一部分使用（见 `docs/brand/LICENSE-brand.txt`）。fork 和修改版本必须移除它们。

## 亮点

<table>
<tr>
<td width="33%" valign="top">

### 忠实还原
真实世界的排版效果：全球文字系统、竖排日文、彩色 emoji、渐变、软蒙版与透明度。所有内容都按作者的意图呈现。

</td>
<td width="33%" valign="top">

### 无所畏惧
常规保存以增量方式追加你的修改，原始字节分毫不动。当损坏对象的 xref 与文件头代次不一致时，编辑会改用全量重写，让两组已接受的引用仍然指向同一个修复后的对象。写入是原子性的，撤销层层深入，误关也不会丢失任何内容。

</td>
<td width="33%" valign="top">

### 数据属于你
无需账号、没有遥测、不上云。离线可用，秒开秒用。引擎、CLI 和应用全部开源。

</td>
</tr>
</table>

---

## 优雅地阅读一切文档

PdfCraft 渲染 PDF 时照顾到让页面显得恰到好处的每个细节：字距与连字、从右到左与复杂文字系统、竖排 CJK、彩色 emoji、着色、混合模式、软蒙版与可选内容。

<p align="center">
  <img src="docs/images/pdfcraft-scripts.png" alt="世界文字系统页：阿拉伯文、希伯来文、天城文、泰文、希腊文、西里尔文、中文、韩文、国际音标、亚美尼亚文、格鲁吉亚文和泰米尔文样张，右缘还有竖排日文" width="100%">
  <br>
  <sub>一页纸上呈现十二种文字系统，外加 125% 缩放下的竖排日文。</sub>
</p>

- **深度缩放依然锐利。** 大页面分块渲染，任意倍率下文字都保持清晰。
- **为存活于坏文件而生。** 每一页都独立渲染，损坏的文档会被修复。在 983 个文件的 pdf.js 测试语料上，崩溃次数为 0。
- **适配各种任务的版式：** 连续、单页、双页、视图旋转、全屏，以及免打扰的阅读模式。
- **浅色与深色主题**，都为长时间使用而精心设计，不伤眼。

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-twoup.png" alt="阅读模式下的双页视图与深色主题：前言与「设置文本」章节的沉底首字和引言块"></td>
<td width="50%"><img src="docs/images/pdfcraft-dark.png" alt="深色主题显示代码与图像章节，带语法着色的代码清单和一幅分形图像，批注面板展开"></td>
</tr>
<tr>
<td align="center"><sub>双页阅读模式，随时投入长阅读</sub></td>
<td align="center"><sub>深色主题，批注面板展开</sub></td>
</tr>
</table>

## 查找、选择与复制

边输入边搜索整个文档，用 <kbd>⌘G</kbd> 逐个跳转匹配项，选中的文本按正确的阅读顺序输出。多栏、从右到左的文字段和 CJK 同样如此。

## 长文档导航

用 `pdfcraft --two-paged file.pdf`（或 `pdfcraft file.pdf --two-paged`）启动，即可让命令行传入的每个 PDF 以非连续双页视图打开。这个可选的启动覆盖不会改动已保存的默认版式偏好，也不会影响从上个会话恢复的 PDF。显式的 `--layout` 选项对当前文档优先于参数顺序；`--default-layout` 对随后打开的文档保持既有行为。

右键点击 PDF 标签页可以关闭它、重新打开最近关闭的文件标签页，或显示其文件。关闭时仍会询问未保存的修改。重新打开读取磁盘上已保存的文件，不会恢复被放弃的编辑。显示操作在资源管理器或访达中选中该文件。在 Linux 和 FreeBSD 上它请求 `org.freedesktop.FileManager1.ShowItems`，当该服务不可用时退回到用 `xdg-open` 打开所在目录。重新打开和显示在 Web 上不可用；对于没有路径的文档，显示也不可用。

书签、页面缩略图和文档自带的页码标签（i、ii、1、2…）让你在长文档中始终清楚方位。在书签面板中搜索书签标题，即使父项折叠着也能找到嵌套条目。匹配项会保留其祖先作为上下文；清除会恢复未过滤的树，而不改变其展开状态。

在 **检查器 ▸ 页面** 中，用 **缩略图大小** 和放大/缩小按钮显示更多页面，或查看更大的预览（50–150%）。它只改变缩略图，不影响多页选择，当前页保持在视野内。该大小属于当前打开的文档视图，重新加载文件后仍然保留；重启后不保留。Agent 可以用 `ui.set {"key":"thumbnail-zoom","value":"75"}` 设置它，并从 `ui.state` 读取 `active.thumbnail_zoom`。

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-find.png" alt="查找栏显示「type」一词的第 10 处匹配（共 16 处），在「富有表现力的字体」章节标题中高亮"></td>
<td width="50%"><img src="docs/images/pdfcraft-bookmarks.png" alt="书签面板显示样张的嵌套大纲，旁边是「世界文字系统」页以及封面、i、ii 等页码标签"></td>
</tr>
<tr>
<td align="center"><sub>边输入边查找：第 10 处匹配（共 16 处）</sub></td>
<td align="center"><sub>嵌套书签与文档自带的页码标签</sub></td>
</tr>
</table>

---

## 像桌面卡片一样整理页面

打开 **整理页面**，一眼看到每一页：
- **选择页面：** 单击、<kbd>⌘</kbd>-单击或 <kbd>⇧</kbd>-单击。
- **修改它们：** 旋转、删除、插入空白页、从另一个文件插入页面、前后移动。
- **撤销一切：** <kbd>⌘Z</kbd>，然后保存。

<p align="center">
  <img src="docs/images/pdfcraft-organize.png" alt="整理页面网格显示样张各页缩略图，其中三页被选中，上方是页面工具栏" width="100%">
  <br>
  <sub>整理页面：选中三页，上方工具栏是页面工具。</sub>
</p>

<table>
<tr>
<td width="50%" valign="top">

**撤销，走得够远。** 每个修改都是历史中的一步，可以来回穿行。编辑菜单会写明这一步（「撤销 旋转页面」），保存之后撤销依然可用。

**值得信赖的保存：**
- *增量式：* 原始字节逐字节保留。
- *原子性：* 文件先写入临时副本，再换入。
- *经校验：* 每次 CI 运行都用 qpdf 独立校验。

当打开的文档超出窗口宽度时，用鼠标滚轮或触控板在标签条上滚动，或使用其水平滚动条。打开或切换文档会把它的标签页带入视野。

未保存的文档在标签页上带有圆点，关闭或退出时都会先询问，不让任何东西丢失。修改每分钟自动保存。如果 PdfCraft 意外退出，下次打开时会提出恢复你的工作。加密文档在磁盘上保持加密。

</td>
<td width="50%" valign="top"><img src="docs/images/pdfcraft-split.png" alt="拆分文档对话框叠在整理视图上，设为每文件一页，并报告将从 13 页创建 13 个文件"><br><sub>拆分文档：每文件一页，13 页变成 13 个文件。</sub></td>
</tr>
</table>

## 合并与拆分，滴水不漏

**合并文件** 把任意数量的 PDF 合而为一。每个文件得到一个书签，它自己的书签嵌套其下。

**提取** 把你选中的页面复制进一个新文档。**拆分** 每隔 *n* 页切开一个文档，或在你指定的页面前切开。

一路上没有任何东西悄悄消失：
- 链接与命名目标会被重新接线到被复制的页面；
- 表单字段保持可交互；
- 图层保留其开/关默认值；
- 附件一并带走。

合并文档的每一页都与源文件逐像素一致。

```sh
pdfcraft-cli combine report.pdf appendix.pdf --out combined.pdf
pdfcraft-cli extract report.pdf --pages 1,3,5-8 --out highlights.pdf
pdfcraft-cli split   report.pdf --every 10 --out-dir parts/
```

---

## 打开受保护文档，尊重其规则

PdfCraft 完整实现了 PDF 标准安全处理器：
- 每个修订版本，从 40 位 RC4 到 AES-256；
- 用户密码与所有者密码，包括用 SASLprep 规范化的 Unicode 密码；
- 加密过滤器与仅加密附件的加密方式。

作者设置了限制的文档会显示清晰的提示，PdfCraft 尊重其权限。输入所有者密码，限制即解除。对加密文档的编辑仍以加密方式、用同样的密钥保存。

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/pdfcraft-properties.png" alt="文档属性对话框的描述标签页，标题、作者、主题和关键词可编辑，另有安全性、字体和高级标签页"><br><sub>文档属性，描述标签页</sub></td>
<td width="50%" valign="top">

**文档属性** 显示：
- 文档的标题、作者、主题和关键词，均可编辑；
- 它使用的字体，以及每个字体是否已嵌入；
- PDF 版本、页面尺寸、标签、字段、图层与附件；
- 完整的安全图景：加密方式、用哪个密码打开，以及每项权限。

</td>
</tr>
</table>

## 批注、表单、图层与附件

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-forms.png" alt="交互表单页，高亮显示文本字段、复选框、单选按钮、列表和签名字段，字段面板列出全部 13 个字段及其值"></td>
<td width="50%"><img src="docs/images/pdfcraft-layers.png" alt="审阅与标记页，高亮、形状、墨迹和 APPROVED 图章叠在 DRAFT 水印下，图层面板显示草稿水印和仅打印注释"></td>
</tr>
<tr>
<td valign="top"><b>表单</b>：每个字段及其当前值，字段高亮，复选框、单选按钮、列表和签名都按作者设计的样式绘制。</td>
<td valign="top"><b>图层</b>：开关可选内容，页面即时重渲染。<b>批注</b>以串列对话呈现，<b>附件</b>可以打开或保存。</td>
</tr>
</table>

## 扫描页面，先读回文字再信任

**扫描和 OCR ▸ 识别文本** 把扫描件变成可搜索的文本——当前页、一个范围，或一个文件夹的文件写成可搜索的副本——读取前可选清理（自动旋转、纠偏、去噪、二值化；词框映射回原始扫描件），还支持第二引擎：已安装的 Tesseract 会加入内置引擎，按你选定的策略合并。可搜索的结果作为一个可撤销的步骤应用；**可编辑文本** 输出则进入 **OCR 校对界面**，每个词都带着引擎的置信度颜色，可疑词一键可达，纠正、用户词典以及对区域或整页的重新 OCR 都在「接受」写入新文档之前完成。**扫描和 OCR ▸ 校正识别文本** 则可在应用前复核任何一次识别。

<p align="center">
  <img src="docs/images/pdfcraft-ocr-verify.png" alt="OCR 校对界面：一份扫描笔记，每个识别出的词按其置信度颜色框出，信息条报告平均置信度 95% 及一个低置信度词，下方是带阈值的置信度图例" width="100%">
  <br>
  <sub>OCR 校对界面：按置信度着色的词语——图例写明了阈值——在应用之前先校对、先纠正。</sub>
</p>

---

## 所有工具，一键可达

按 <kbd>⌘K</kbd> 搜索每个工具和命令，或浏览 **所有工具** 目录。仍在开发中的工具会标注将交付它们的里程碑。

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-palette.png" alt="命令面板搜索「page」，列出页面网格、页面标签、旋转页面、插入页面、删除页面、提取页面等，每项都注明所属工具"></td>
<td width="50%"><img src="docs/images/pdfcraft-tools.png" alt="欢迎使用 PdfCraft 主屏，含推荐工具、一个最近文件、一条隐私说明，以及侧栏中的完整工具目录"></td>
</tr>
<tr>
<td align="center"><sub><kbd>⌘K</kbd> 命令面板</sub></td>
<td align="center"><sub>主屏与所有工具目录</sub></td>
</tr>
</table>

---

## 跨平台运行，数据属于你

- **在 macOS、Windows、Linux 和 FreeBSD 上原生运行**，并通过 WebAssembly **在浏览器中运行**，全部出自同一份 Rust 代码库。Windows 构建提供 x64、x86 和 ARM64（Windows on ARM，无需模拟）；每一处 ARM64 改动都在 CI 的 ARM64 真机上测试。
- **隐私始于设计。** 文档永远不会离开你的机器。没有账号、没有遥测、没有云端处理。
- **引擎至上。** 解析、渲染和编辑都在可复用的库 crate 中。界面只是其上一层可替换的外壳。
- **可脚本化。** `pdfcraft-cli` 工具（见[也为 Agent 而建](#也为-agent-而建)）覆盖检查、渲染、提取文本、编辑、合并、提取页面和拆分。健壮性扫描与应用共用同一个引擎。

```sh
pdfcraft-cli info  form.pdf                                  # 结构输出为 JSON
pdfcraft-cli text  paper.pdf --page 3                        # 按阅读顺序的文本
pdfcraft-cli edit  in.pdf --rotate 1,2:90 --delete 5 --title "Q3" --out out.pdf
```

---

## 也为 Agent 而建

每一项引擎功能都可以脱离 GUI 使用，通过一张以 JSON Schema 描述的工具表：打开、检查、把页面渲染为 PNG、提取和查找文本、旋转、删除、移动和插入页面、编辑书签和页码标签、添加、回复、改样式和删除批注（只要点名一句话就能高亮它）、列出并填写表单字段、用密码保护、设置元数据、撤销与重做、保存、合并、提取和拆分。三个入口共享这张表：

- **`pdfcraft-cli run`**，用于一次性调用和 JSON 脚本：

  ```sh
  pdfcraft-cli tools                                        # 每个工具及其 JSON Schema
  pdfcraft-cli run text_find doc=1 query=invoice            # key=value；值按 JSON 解析
  pdfcraft-cli run --script review.json                     # 例如 comment_add {"type": "highlight", "find": "total due"}
  pdfcraft-cli run --script steps.json --root ./work        # 一个会话里执行多个步骤
  pdfcraft-cli run --script steps.json --report             # 一份 JSON 文档：每步的序号、工具、状态、结果或错误
  ```

  加上 `--root`，脚本各步骤读写的每个文件都留在该目录内，包括某一步用 `"out"` 保存的 PNG（脚本本身从你指定的位置读取）。

- **一个 MCP 服务器**，面向 Claude 等 AI Agent。**它是可选开启的：** PdfCraft 从不自行启动它，也不打开任何网络端口。它只在 Agent 启动 `pdfcraft-cli mcp` 时运行，通过 stdin/stdout 通信，Agent 断开即停止。要启用它，把它加入你的 Agent 的 MCP 配置：

  ```json
  { "mcpServers": { "pdfcraft": { "command": "pdfcraft-cli", "args": ["mcp", "--root", "/path/to/your/pdfs"] } } }
  ```

  `--compact` 缩小 Agent 需要阅读的工具清单：`tools/list` 只返回约十个核心工具外加 `tool_search` 和 `tool_call`，由它们查找并运行其余所有工具，清单消耗的 token 大幅减少。每个工具依然可用。

  `--root` 把 Agent 可读写的每个文件都限制在一个目录内。完全不想要服务器的构建可以用 `cargo build -p pdfcraft-cli --no-default-features`。

- **Rust API**（`pdfcraft_automation::Automation::call`），用于嵌入。

编辑保存在内存中、可撤销，直到执行 `doc_save`。保存到同一文件会追加一次增量更新，原始字节得以保留，且写入是原子性的。未保存的修改永远不会被悄悄丢弃。

### 驱动应用本身

用 `pdfcraft --control ~/.pdfcraft-control.json` 启动桌面应用，Agent 就能看到并操作真实的界面：带标签和位置的控件树（来自无障碍树）、点击、输入、按键、命令、视图选项和截图。这同样默认关闭。它只监听回环地址，每个连接都必须出示写入该文件的随机令牌，只有你能读到它。

请把控制文件放在只有你能写入的目录里，不要放在 `/tmp` 之类的共享目录：别的用户可以先在那里创建该文件，接收你的命令。`pdfcraft-cli ui` 会拒绝符号链接的控制文件、他人拥有的控制文件，以及其他用户或管理员等组可读写的控制文件：在 macOS、Linux 和 FreeBSD 上依据其所有者和权限位（应用以 600 模式写入），在 Windows 上依据其所有者和访问列表（应用给出的列表只含你与 SYSTEM）。应用写不了该文件就不启动。在 Windows 上 cmd.exe 不展开 `~`：请使用 `%USERPROFILE%\.pdfcraft-control.json`。

```sh
pdfcraft-cli ui --control ~/.pdfcraft-control.json inspect query=rotate      # 查找控件
pdfcraft-cli ui --control ~/.pdfcraft-control.json click label="Organize pages"
pdfcraft-cli ui --control ~/.pdfcraft-control.json key key=K modifiers='["command"]'
pdfcraft-cli ui --control ~/.pdfcraft-control.json command id=comment.square   # 选一个工具，然后绘制：
pdfcraft-cli ui --control ~/.pdfcraft-control.json drag from='[400,300]' to='[600,420]'
pdfcraft-cli ui --control ~/.pdfcraft-control.json screenshot --out window.png
pdfcraft-cli ui --control ~/.pdfcraft-control.json resize width=1200 height=800
pdfcraft-cli ui --control ~/.pdfcraft-control.json focus label="Read"
pdfcraft-cli ui --control ~/.pdfcraft-control.json inspect focused=true
pdfcraft-cli ui --control ~/.pdfcraft-control.json quit
```

`ui.panel` 打开、关闭或调整侧面板：`{"panel":"tools"|"side","open":true|false,"width":320}`。
`tools` 是工具面板，`side` 是 rail 打开的面板（重新打开显示上次打开的那个）。
`width` 会被限制在面板的上下限内（工具面板 240–520，侧面板 260–520 点）。`ui.dock.reset`
重置侧面板：工具面板在左侧打开，恢复默认宽度。控制通道直接接受这些方法；
`ui.command` 也接受 `{"id":"ui.panel","params":{...}}`。保存的偏好会记住
工具面板在哪一侧、哪些面板开着以及它们的宽度。无效的请求会返回错误，而不改动
文档或面板。


`resize` 请求一个原生内窗的逻辑点尺寸（每个维度必须在 320 到 8192 之间）；窗口管理器可能会加以约束。`state` 报告观测到的 `window.width`、`window.height` 和 `window.pixels_per_point`。`focus` 恰好接受一个控件 `id`，或一个唯一的、已启用且可聚焦的 `label`；随后的 `key` 请求会遍历或激活真实的控件。`inspect` 包含可聚焦性，并接受 `focused` 过滤。`quit` 不接受参数：干净的文档正常退出，而有未保存的编辑或正在输入时则弹出既有的 保存/不保存/取消 提示并返回 `quitting: false, needs_confirmation: true`。它从不悄悄丢弃工作。窗口尺寸调整和应用退出仅限原生。

---

## 构建方式

PdfCraft 是一个由专注的 crate 组成的 Cargo workspace，分层设计使核心永不依赖 UI：

| Crate | 职责 |
|---|---|
| `pdfcraft-filters` | 全部 PDF 流过滤器（Flate、LZW、ASCII85、RunLength、预测器），编码与解码，经属性测试 |
| `pdfcraft-crypt` | 标准安全处理器：RC4、AES-128/256、修订版 2–6、权限 |
| `pdfcraft-cos` | PDF 对象层：宽容解析、修复、写时复制编辑、增量与全量写出 |
| `pdfcraft-organize` | 页面操作、合并 / 提取 / 拆分、书签、页码标签、文档信息 |
| `pdfcraft-fonts` | 字体度量与编码，用于生成外观流 |
| `pdfcraft-annot` | 批注：便签、文本标记、形状、墨迹和文本框的构建器与外观流；回复、状态、编辑 |
| `pdfcraft-forms` | 交互表单：字段模型、以重新生成的外观填写、清空表单 |
| `pdfcraft-render` | 渲染、检查与按阅读顺序提取文本 |
| `pdfcraft-engine` | 每个前端共用的门面：会话、编辑、撤销、保存、工具目录 |
| `pdfcraft-automation` | Agent 控制：无头工具表、`pdfcraft-cli run`，以及可选的 MCP 服务器 |
| `pdfcraft-ui-egui` | 桌面与 Web 界面 |

**质量门禁。** 每个改动都要通过同一套自动化检查：
- 格式化，以及把警告当作错误的 Clippy；
- 200 多个单元、属性和 UI 测试；
- crate 分层规则检查与 WebAssembly 构建检查；
- 资产许可证审计。

在此之上，还有两道针对真实文件的语料扫描：
- **打开与渲染：** 983 个 pdf.js 测试文件中 963 个干净地打开并渲染，崩溃数为 0。
- **打开、编辑与保存往返：** 958 个成功。

输出用独立实现交叉验证：每次 CI 运行都用 hayro 和 qpdf 验证，poppler 则按需跑语料
（`cargo xtask text-oracle`）。

PdfCraft 是洁净室实现。它的行为来自 ISO 32000 规范与黑盒观察，从不来自任何他人的代码。每个图标、字体和图像都采用公开许可，并逐项列在 [ATTRIBUTION.md](ATTRIBUTION.md) 中。

## 快速开始

构建需要 Rust 1.95 或更高版本。

```sh
git clone https://github.com/storytold/pdfcraft
cd pdfcraft
cargo xtask models                                # 拉取扫描和 OCR 需要的 OCR 模型（release 构建会包含它们）
cargo run --release -p pdfcraft -- some.pdf     # 桌面应用
cargo xtask demo-pdf                              # 构建这些截图所用的样张 PDF
cargo xtask screenshots                           # 重新生成本 README 的每一张截图
```

界面语言在 **菜单 → 编辑 → 偏好设置…** 中选择（macOS 上为 Command-逗号，
其他平台为 Ctrl-逗号，没有打开文档时同样可用；自动跟随系统语言；
见 [docs/localization.md](docs/localization.md)），选择会被保存。日文覆盖命令、
对话框、面板和键盘快捷键。命令搜索接受翻译后的标签、英文标签和稳定的命令 id；
文件名、PDF 内容、作者名、自定义动作名以及来自引擎或操作系统的错误细节保留其原文。

日文字体来自 [craft-fonts](https://github.com/storytold/craft-fonts)，是每个发行版都包含的可选构建输入。要在构建时启用它们（日文界面文本，以及被编辑 PDF 中的日文文本）：

```sh
git clone https://github.com/storytold/craft-fonts ../craft-fonts
CRAFT_FONTS_DIR=../craft-fonts cargo run --release -p pdfcraft -- some.pdf
```

每个 [GitHub release](https://github.com/storytold/pdfcraft/releases) 都提供 macOS、
Windows、Linux（AppImage、Flatpak、`.deb`、`.rpm` 和 tar 包）、FreeBSD 和 Web 的现成构建；见
[下载](#下载)。在 Gentoo 上，社区维护的 [::snakebyte
overlay](https://github.com/switch87/snakebyte-overlay) 把 Linux 发行版打包为
`app-text/pdfcraft-bin`（非 PdfCraft 团队维护）：

```sh
eselect repository add snakebyte git https://github.com/switch87/snakebyte-overlay.git
emaint sync -r snakebyte
echo 'app-text/pdfcraft-bin ~amd64' >> /etc/portage/package.accept_keywords/pdfcraft
emerge --ask app-text/pdfcraft-bin
```

日志、环境变量和其他开发说明见 [docs/development.md](docs/development.md)。

## 后续规划

PdfCraft 还年轻，但前进很快。目标是这样一个工作台：查看、整理、批注、填写、签署和编辑 PDF，兼顾专业与日常工作流。

**目前的真实状况（2026 年 10 月）：** PdfCraft 处于 **alpha** 阶段。大多数核心离线 PDF 功能已具雏形（[docs/target-app-parity.md](docs/target-app-parity.md) 追踪的功能完成 57%，核心必备项完成 94%）。对日常使用（查看、批注、填写和签署表单、整理页面）就绪度约 55%；全部专业工作流约 49%；只使用必备功能的话约 66%。每个日常工作流都能走通，但转换与分享偏弱：没有 office 文档转 PDF，.docx 导出会丢失版式。

- **今天已经好用：** 查看与搜索；整理、合并与拆分；多数类型的批注；填写和制作表单（带沙箱 JavaScript）；密码、密文与清理；基础数字签名；打印；无障碍检查器；通过 CLI 和 MCP 的 Agent 控制。
- **暂时借用：** 在我们自己的渲染器建成之前，页面由 `hayro` crate 绘制。
- **薄弱或缺失：** 对既有文本的可靠编辑（尤其 CJK 与从右到左文字）、拉丁文字之外的 OCR、office 文档导入导出、签名令牌与在线长期验证、Preflight 与 PDF/X/UA、Web 版打印、物理打印机保真度，以及完整的 XFA 表单。
- **持续加固：** 模糊测试仍会在恶意文件上发现崩溃和挂起；每一个都以回归测试收尾。质量尚未做并排基准测试。

**接下来的顺序：** office 文档转 PDF 和保留版式的 .docx 导出、已报告的缺陷与中文界面字体、针对参考渲染器的保真度测试台、编辑既有内容，然后是专业工作流（OCR、office 格式、Preflight、签名、无障碍标记）和 1.0 打磨。

摘要在 **[ROADMAP.md](ROADMAP.md)**；按维度和领域的完整评估在 [docs/target-app-parity.md](docs/target-app-parity.md)，按优先级排列的差距在 [docs/gaps.md](docs/gaps.md)，里程碑在 [docs/roadmap.md](docs/roadmap.md)。

---

## 下载

**第一次使用 PdfCraft？** 从 [getartcraft.com 的 PdfCraft 页面](https://getartcraft.com/apps/pdfcraft) 下载，这是最简单的安装方式。

**想要特定的构建或格式？** 在 GitHub 上，[最新 release](https://github.com/storytold/pdfcraft/releases/latest) 列出了下列所有构建，[全部 releases](https://github.com/storytold/pdfcraft/releases) 有更早的版本及其说明。文件名中的 `<ver>` 是版本号，`SHA256SUMS.txt` 为每个文件列出校验和。

### Windows

| 构建 | 安装包 | 便携版 |
|---|---|---|
| x64（64 位 Intel/AMD） | `pdfcraft-<ver>-windows-x64.msi` | `pdfcraft-<ver>-windows-x64-portable.zip` |
| arm64（骁龙及其他 ARM 电脑） | `pdfcraft-<ver>-windows-arm64.msi` | `pdfcraft-<ver>-windows-arm64-portable.zip` |
| x86（32 位） | `pdfcraft-<ver>-windows-x86.msi` | `pdfcraft-<ver>-windows-x86-portable.zip` |

安装包与可执行文件均经过代码签名。

便携 zip 可从任意文件夹运行，包括 U 盘。它的 `portable.txt` 会把设置、日志和崩溃恢复保存在 `pdfcraft.exe` 旁边的 `PdfCraftData` 文件夹里，不写入 `%APPDATA%`；删掉该文件即可使用正常的按用户目录。
Windows 不会自动把便携版作为默认 PDF 应用，因为它不注册任何东西；
`portable.txt` 里有为你的用户注册的 PowerShell 命令，以及如何撤销。

MSI 默认只为你的账户安装，不需要管理员权限。要为所有用户安装，可在其首页选择
「这台计算机上的所有人」，或在提升权限的终端传入 `ALLUSERS=1`。它会向 PDF 文件的右键菜单添加「用 PdfCraft 编辑」
和「在 PdfCraft 中合并文件」（选中多个 PDF：它们会进入正在运行的 PdfCraft 的合并文件标签页），向文件资源管理器中
图像（.png .jpg .jpeg .tif .tiff .gif .bmp .jp2 .j2k .jpx）的右键菜单添加「用 PdfCraft 创建 PDF…」（Windows 11 上位于
「显示更多选项」之下），而不改变默认打开它们的应用。若要无人值守部署且不要桌面快捷方式（全体用户安装请加
`ALLUSERS=1`，在提升权限的终端执行）：

```powershell
msiexec /i "pdfcraft-<ver>-windows-x64.msi" /qn /norestart INSTALLDESKTOPSHORTCUT=0
```

| 属性 | `=0` 省略 |
|---|---|
| `INSTALLDESKTOPSHORTCUT` | 桌面快捷方式 |
| `INSTALLPDFCONTEXTMENU` | PDF 文件上的「用 PdfCraft 编辑」和「在 PdfCraft 中合并文件」 |
| `INSTALLIMAGECONTEXTMENU` | 图像上的「用 PdfCraft 创建 PDF…」 |

首次安装时三项都开启。升级时保持已装版本的现状：已有
的快捷方式或菜单项保持存在，缺失的（安装时省略，或被用户删除的桌面快捷方式）保持缺失，
无需重复传参。命令行上的值始终优先：`=1` 恢复，`=0` 移除。从还没有某个菜单的旧版本升级
（PDF 菜单为 0.6.0 及更早，图像菜单为 0.2.1 及更早）会像首次安装一样添加它。请使用与你架构匹配的 MSI。不支持按用户安装的
路径覆盖。

要安装到默认 `ArtCraft\PdfCraft` 文件夹之外的其他位置，可在欢迎页修改文件夹（直接输入或浏览…），或在命令行传入：
`INSTALLFOLDER="D:\Apps\PdfCraft"`。安装对象以第一页的选择为准（命令行加 `ALLUSERS=1`
则为所有人）。升级时保持已装版本使用的文件夹，除非命令行给出另一个。

**固定校验和，而不仅是版本号。** 一个版本的候选发布共享其 MSI 版本号（MSI 版本号只有数字，1.2.3-rc.1 和 1.2.3 都是 1.2.3），而安装器允许同版本的 MSI 无提示地替换已装的那份。两个不同的 `0.7.1` MSI 靠版本号无法区分，所以如果你的部署工具会校验文件，请从 `SHA256SUMS.txt` 固定其 SHA-256（`Get-FileHash <file> -Algorithm SHA256`）。

**签名身份。** Windows MSI 和两个可执行文件通过 Azure Trusted Signing 签名，证书颁发给 `Learning Machines Inc`（美国佐治亚州亚特兰大）。macOS 应用和命令行工具以 Developer ID `Learning Machines LLC (DJ6XS33FX8)` 签名并公证。MSI 的制造商（「已安装的应用」中显示的发布者）是
`Learning Machines LLC`。

### macOS

| 构建 | 文件 | 说明 |
|---|---|---|
| 应用，universal（Apple 芯片 + Intel） | `pdfcraft-<ver>-macos-universal.dmg` | 已签名并公证 |
| 命令行工具，universal | `pdfcraft-cli-<ver>-macos-universal.zip` | 已签名并公证 |

### Linux

| 格式 | x86_64 | aarch64 (ARM64) | 说明 |
|---|---|---|---|
| AppImage | `pdfcraft-<ver>-linux-x86_64.AppImage` | `pdfcraft-<ver>-linux-aarch64.AppImage` | 到处可运行；通过 [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate)（`.zsync` 文件）自更新 |
| Flatpak | `pdfcraft-<ver>-linux-x86_64.flatpak` | `pdfcraft-<ver>-linux-aarch64.flatpak` | 沙箱化；`flatpak install --user <file>` |
| Debian/Ubuntu | `pdfcraft-<ver>-linux-x86_64.deb` | `pdfcraft-<ver>-linux-aarch64.deb` | |
| Fedora/RHEL/openSUSE | `pdfcraft-<ver>-linux-x86_64.rpm` | `pdfcraft-<ver>-linux-aarch64.rpm` | |
| Tar 包 | `pdfcraft-<ver>-linux-x86_64.tar.gz` | `pdfcraft-<ver>-linux-aarch64.tar.gz` | 解压到任何地方 |
| 命令行工具 | `pdfcraft-cli-<ver>-linux-x86_64.tar.gz` | `pdfcraft-cli-<ver>-linux-aarch64.tar.gz` | 仅 `pdfcraft-cli`（及其可选的 MCP 服务器），用于服务器、CI 和 Agent |

RISC-V (riscv64) 构建仅提供 tar 包：`pdfcraft-<ver>-linux-riscv64.tar.gz` 和 `pdfcraft-cli-<ver>-linux-riscv64.tar.gz`。它们为交叉编译，需要 glibc 2.39 或更新（Ubuntu 24.04+、Debian 13+）。

其余 Linux 构建需要 glibc 2.35 或更新（Ubuntu 22.04+、Debian 12+、Fedora 36+、RHEL 10）。

### FreeBSD

| 构建 | 文件 |
|---|---|
| x86_64 | `pdfcraft-<ver>-freebsd-x86_64.tar.gz` |

### Web (WebAssembly)

| 构建 | 文件 | 说明 |
|---|---|---|
| 静态站点 | `pdfcraft-web-<ver>.zip` | 在现代浏览器中运行；可托管在任何静态服务器上 |

---

## Crafting 应用家族

PdfCraft 是 **Crafting 应用家族** 的一员：[ArtCraft](https://getartcraft.com/) 团队出品的免费开源创作工具，每一款都用 Rust 从零写就，每一款都能独当一面。

| | 应用 | 用途 | 代码 | 了解更多 |
|:-:|---|---|---|---|
| <img src="https://raw.githubusercontent.com/storytold/photocraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.photocraft.png" alt="" width="32" height="32"> | **PhotoCraft** | 图像编辑：图层、蒙版、文字与真正的 PSD 文件 | [GitHub](https://github.com/storytold/photocraft) | [官网](https://getartcraft.com/apps/photocraft) |
| <img src="https://raw.githubusercontent.com/storytold/vectorcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.vectorcraft.png" alt="" width="32" height="32"> | **VectorCraft** | 矢量插画 | [GitHub](https://github.com/storytold/vectorcraft) | [官网](https://getartcraft.com/apps/vectorcraft) |
| <img src="https://raw.githubusercontent.com/storytold/filmcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.filmcraft.png" alt="" width="32" height="32"> | **FilmCraft** | 视频剪辑、调色与声音 | [GitHub](https://github.com/storytold/filmcraft) | [官网](https://getartcraft.com/apps/filmcraft) |
| <img src="https://raw.githubusercontent.com/storytold/lightcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.lightcraft.png" alt="" width="32" height="32"> | **LightCraft** | 照片库与 raw 冲印 | [GitHub](https://github.com/storytold/lightcraft) | [官网](https://getartcraft.com/apps/lightcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pdfcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.pdfcraft.png" alt="" width="32" height="32"> | **PdfCraft** | 阅读、整理与保护 PDF | [GitHub](https://github.com/storytold/pdfcraft) | [官网](https://getartcraft.com/apps/pdfcraft) |
| <img src="https://raw.githubusercontent.com/storytold/effectcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.effectcraft.png" alt="" width="32" height="32"> | **EffectCraft** | 动态图形与视觉特效 | [GitHub](https://github.com/storytold/effectcraft) | [官网](https://getartcraft.com/apps/effectcraft) |
| <img src="https://raw.githubusercontent.com/storytold/designcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.designcraft.png" alt="" width="32" height="32"> | **DesignCraft** | 页面排版与出版 | [GitHub](https://github.com/storytold/designcraft) | [官网](https://getartcraft.com/apps/designcraft) |
| <img src="https://raw.githubusercontent.com/storytold/figcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.figcraft.png" alt="" width="32" height="32"> | **FigCraft** | 界面设计与原型 | [GitHub](https://github.com/storytold/figcraft) | [官网](https://getartcraft.com/apps/figcraft) |
| <img src="https://raw.githubusercontent.com/storytold/wordcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.wordcraft.png" alt="" width="32" height="32"> | **WordCraft** | 文字处理与文档 | [GitHub](https://github.com/storytold/wordcraft) | [官网](https://getartcraft.com/apps/wordcraft) |
| <img src="https://raw.githubusercontent.com/storytold/soundcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.soundcraft.png" alt="" width="32" height="32"> | **SoundCraft** | 录音与音频编辑 | [GitHub](https://github.com/storytold/soundcraft) | [官网](https://getartcraft.com/apps/soundcraft) |
| <img src="https://raw.githubusercontent.com/storytold/deckcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.deckcraft.png" alt="" width="32" height="32"> | **DeckCraft** | 演示文稿与幻灯片 | [GitHub](https://github.com/storytold/deckcraft) | [官网](https://getartcraft.com/apps/deckcraft) |
| <img src="https://raw.githubusercontent.com/storytold/cadcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.cadcraft.png" alt="" width="32" height="32"> | **CADCraft** | 计算机辅助设计 | [GitHub](https://github.com/storytold/cadcraft) | [官网](https://getartcraft.com/apps/cadcraft) |
| <img src="https://raw.githubusercontent.com/storytold/gridcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.gridcraft.png" alt="" width="32" height="32"> | **GridCraft** | 电子表格与数据 | [GitHub](https://github.com/storytold/gridcraft) | [官网](https://getartcraft.com/apps/gridcraft) |
| <img src="https://raw.githubusercontent.com/storytold/texturecraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.texturecraft.png" alt="" width="32" height="32"> | **TextureCraft** | 3D 纹理绘制 | [GitHub](https://github.com/storytold/texturecraft) | [官网](https://getartcraft.com/apps/texturecraft) |
| <img src="https://raw.githubusercontent.com/storytold/craft-anything/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.craft-anything.png" alt="" width="32" height="32"> | **Craft Anything** | 看懂任何软件如何工作，然后做出你自己的 | [GitHub](https://github.com/storytold/craft-anything) | [官网](https://getartcraft.com/apps/craft-anything) |
| <img src="https://raw.githubusercontent.com/tangency-labs/solidcraft/main/assets/icons/app/linux/exports/hicolor/64x64/apps/io.tangencylabs.solidcraft.png" alt="" width="32" height="32"> | **SolidCraft** | Tangency Labs 出品的参数化 3D CAD（社区应用） | [GitHub](https://github.com/tangency-labs/solidcraft) | |

还有 [**ArtCraft**](https://getartcraft.com/) 本身——我们面向想要真正掌控力的艺术家的 AI 图像与视频工作室。

<br>

<p align="center">
  <a href="https://getartcraft.com/"><img alt="ArtCraft" src="docs/brand/artcraft-logo.svg" width="120"></a>
</p>

<p align="center">
  <a href="https://getartcraft.com/">getartcraft.com</a> ·
  <a href="https://getartcraft.com/apps">Crafting 应用家族</a> ·
  <a href="https://getartcraft.com/apps/pdfcraft">PdfCraft</a>
</p>

---

## 许可与致谢

PdfCraft 以 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双许可发布，任选其一。
版权所有 (c) 2026 ArtCraft Team 及 PdfCraft 贡献者。必需声明见 [NOTICE](NOTICE)。

捆绑的字体、图标、图像及其他资产保留各自的开源许可；每一项都连同其作者、来源和许可
列在 [ATTRIBUTION.md](ATTRIBUTION.md) 中。发行构建还内嵌
[craft-fonts](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md) 的日文字体
（SIL Open Font License 1.1）。

[`docs/brand/`](docs/brand/) 中的 ArtCraft 名称、字标和标志是 ArtCraft
团队的商标，不在本许可覆盖范围内。它们只能在未修改的前提下、依据
[`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)、作为本仓库和 PdfCraft
的一部分使用。fork 和修改版本必须移除它们。

<p align="center">
  <a href="https://getartcraft.com/"><img alt="ArtCraft" src="docs/brand/artcraft-mark.svg" width="28"></a><br>
  <sub>由 <a href="https://getartcraft.com/">ArtCraft</a> 团队与社区打造。</sub>
</p>

工具面板在左侧，或在偏好设置 ▸ 工具面板方向中改为右侧。rail 固定在右缘，并在其旁打开一个侧面板。拖动面板的内缘即可调整大小；宽度会被记住。F4 显示或隐藏侧面板，Shift+F4 显示或隐藏工具面板（也在视图菜单中）；视图 ▸ 重置侧面板恢复默认布局。
