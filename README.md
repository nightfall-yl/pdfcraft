<p align="center">
  <a href="https://getartcraft.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/artcraft-logo-white.svg">
      <img alt="ArtCraft" src="docs/brand/artcraft-logo.svg" width="200">
    </picture>
  </a>
</p>


<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.pdfcraft.png" width="128" height="128" alt="PdfCraft 图标：一个红色的 PDF 方块">
</p>

<h1 align="center">PdfCraft</h1>

<p align="center">
  <b>PDF 工作台；一款开源、现代的 PDF 阅读器和编辑器，纯 Rust 打造。</b><br>
  从底层用 Rust 编写，快速的原生应用，可阅读、整理、合并、拆分和加密 PDF。<br>
  macOS · Windows · Linux · FreeBSD · 网页
</p>

<p align="center">
  <img alt="许可证：MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-b70228?style=flat-square">
  <img alt="使用 Rust 编写" src="https://img.shields.io/badge/written%20in-Rust-8a011e?style=flat-square">
  <img alt="平台：macOS、Windows、Linux、FreeBSD、网页" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20web-b70228?style=flat-square">
  <img alt="无需账号，无遥测" src="https://img.shields.io/badge/no%20account-no%20telemetry-8a011e?style=flat-square">
  <br>
  <a href="https://sonarcloud.io/project/overview?id=storytold_pdfcraft"><img alt="由 SonarCloud 扫描" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="由 CodeRabbit 审核" src="https://img.shields.io/coderabbit/prs/github/storytold/pdfcraft?style=flat-square&label=Reviewed%20by%20CodeRabbit&logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://discord.gg/artcraft"><img alt="加入 ArtCraft Discord 社区" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<p align="center">
  <a href="https://getartcraft.com/apps/pdfcraft"><b>getartcraft.com 上的 PdfCraft</b></a> ·
  <a href="https://getartcraft.com/">ArtCraft</a> ·
  <a href="https://getartcraft.com/apps">所有 Crafting 应用</a>
</p>

<br>

<p align="center">
  <img src="docs/images/pdfcraft-viewer.png" alt="PdfCraft 打开 PdfCraft Showcase 封面页，左侧为所有工具面板，右侧为 20 条串接评论" width="100%">
  <br>
  <sub>PdfCraft Showcase，一份 13 页的示例 PDF，打开时显示所有工具面板和串接评论。</sub>
</p>

> [!NOTE]
> **ArtCraft 是一个由各行各业的艺术家组成的社区。** 数字艺术、生成式艺术、音乐、
> 游戏 &mdash; 只要你在创造东西，你就是我们的一员。**[来 Discord 打个招呼吧](https://discord.gg/artcraft)。**

<p align="center">
  <a href="#核心亮点">核心亮点</a> ·
  <a href="#漂亮地阅读一切">阅读</a> ·
  <a href="#搜索选中复制">搜索</a> ·
  <a href="#像桌上卡片一样整理页面">整理</a> ·
  <a href="#合并不丢失任何东西">合并 &amp; 拆分</a> ·
  <a href="#打开受保护文档并尊重其规则">加密</a> ·
  <a href="#评论表单图层和附件">表单 &amp; 图层</a> ·
  <a href="#随处运行数据归你">随处</a> ·
  <a href="#也为智能体而造">智能体</a> ·
  <a href="#构建架构">架构</a> ·
  <a href="#快速上手">快速上手</a> ·
  <a href="#发展路线">发展路线</a> ·
  <a href="#下载">下载</a> ·
  <a href="#Crafting 应用家族">Crafting 应用</a>
</p>

---

## 社区

PdfCraft 隶属于 [ArtCraft](https://getartcraft.com)。来打个招呼、获取帮助、关注开发动态：

- **Discord: [discord.gg/artcraft](https://discord.gg/artcraft)**。这是获取帮助和分享反馈最快的方式。应用标题栏里有一个 Discord 按钮。
- [如果应用打开后窗口冻结，收集 Windows 启动日志](docs/windows-renderer-startup.md#if-the-window-freezes-at-startup)。
- **官网：** [getartcraft.com/apps/pdfcraft](https://getartcraft.com/apps/pdfcraft)
- **源码：** [github.com/storytold/pdfcraft](https://github.com/storytold/pdfcraft)

`docs/brand/` 中的 ArtCraft 名称和标志是 ArtCraft 团队的商标，不属于开源内容。它们只能未经修改地使用，且只能作为 PdfCraft 的一部分（详见 `docs/brand/LICENSE-brand.txt`）。Fork 和修改版本必须移除它们。

## 核心亮点

<table>
<tr>
<td width="33%" valign="top">

### 忠于原作
真实的排版效果：世界各国文字排版、日文竖排、彩色表情、渐变、柔和遮罩和透明度。所有内容都按作者本意渲染。

</td>
<td width="33%" valign="top">

### 数据安全
普通保存会追加变更，原始字节保持原样不动。当 xref 和 header 代数不一致时，对损坏对象的编辑会完整重写文件，保持已接受引用都连接到同一个修复后的对象。写入是原子的，撤销历史很深，即使不小心关闭也不会丢失任何东西。

</td>
<td width="33%" valign="top">

### 完全属于你
无需账号，无遥测，不上云。离线可用，瞬间打开。引擎、CLI 和应用全部开源。

</td>
</tr>
</table>

---

## 漂亮地阅读一切

PdfCraft 渲染 PDF 时关注让页面看起来舒服的每个细节：字距和连字、从右到左和复杂文字、中日韩竖排、彩色表情、底纹、混合模式、柔和遮罩和可选内容。

<p align="center">
  <img src="docs/images/pdfcraft-scripts.png" alt="世界文字排版示例页：阿拉伯文、希伯来文、天城文、泰文、希腊文、西里尔文、中文、韩文、IPA、亚美尼亚文、格鲁吉亚文和泰米尔文示例，右侧为日文竖排" width="100%">
  <br>
  <sub>一页展示十二种文字系统，外加日文竖排，缩放 125%。</sub>
</p>

- **深度缩放始终清晰。** 大页面以瓦片方式渲染，任意放大倍率下文字都保持锐利。
- **天生能对付坏文件。** 每页独立渲染，损坏文档会被自动修复。在 983 个文件的 pdf.js 测试语料库上，结果是 0 次崩溃。
- **满足不同任务的布局：** 连续页、单页、双页并排、视图旋转、全屏以及无干扰的阅读模式。
- **浅色和深色主题**，两种都为长时间使用而设计，保护眼睛。

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-twoup.png" alt="深色主题下的双页阅读模式：前言和正文章节，带首字下沉和引用块"></td>
<td width="50%"><img src="docs/images/pdfcraft-dark.png" alt="深色主题显示代码和图片章节、语法着色的代码段和分形图片，评论面板已打开"></td>
</tr>
<tr>
<td align="center"><sub>双页阅读模式，适合长时间阅读</sub></td>
<td align="center"><sub>深色主题，评论面板已打开</sub></td>
</tr>
</table>

## 搜索、选中、复制

边输入边搜索整个文档，用 <kbd>⌘G</kbd> 步进查看匹配结果，选中的文本能保持正确的阅读顺序。对多栏、从右到左的段落和中日韩文字同样适用。

## 长文档导航

用 `pdfcraft --two-paged file.pdf`（或 `pdfcraft file.pdf --two-paged`）启动，即可让命令行打开的每个 PDF 以双页非连续视图呈现。这个可选启动参数不会改变已保存的默认布局偏好或从上一次会话恢复的 PDF。显式的 `--layout` 选项不论文字顺序如何都对活动文档优先生效；`--default-layout` 则保持原有行为，对后续打开的文档生效。

右键点击 PDF 标签可关闭它、重新打开上一个关闭的文件标签，或在 Finder / 资源管理器中显示文件。关闭时仍会询问是否有未保存的更改。重新打开从磁盘读取已保存的文件，不会恢复已放弃的编辑。显示文件在资源管理器或 Finder 中选中它。在 Linux 和 FreeBSD 上会请求 `org.freedesktop.FileManager1.ShowItems`，该服务不可用时回退为用 `xdg-open` 打开所在目录。重新打开和显示文件在网页版不可用；显示文件对无路径文档也不可用。

书签、页面缩略图和文档自带的页面标签（i、ii、1、2…）帮助你在长文档中定位。在书签面板里搜索书签标题，即使父目录折叠了也能找到嵌套条目。匹配项会保留其祖先以提供上下文；清除恢复未过滤的树，不改变其展开状态。

在 **检查器 > 页面** 中，使用 **缩略图尺寸** 和较小/较大按钮来展示更多页面或查看更大的预览（50–150%）。这只改变缩略图，不影响多页选择和当前页面。尺寸属于打开的文档视图，重新加载文件后保持不变；但重启后不会被记住。智能体可以用 `ui.set {"key":"thumbnail-zoom","value":"75"}` 设置，并用 `ui.state` 读取 `active.thumbnail_zoom`。

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-find.png" alt="搜索栏显示单词 'type' 的第 10 / 16 个匹配，在标题 Expressive Type 中高亮"></td>
<td width="50%"><img src="docs/images/pdfcraft-bookmarks.png" alt="书签面板展示示例文档的嵌套大纲，旁边是 Cover、i 和 ii 等页面标签，右侧是世界文字页面"></td>
</tr>
<tr>
<td align="center"><sub>边输入边搜索：第 10 / 16 个匹配</sub></td>
<td align="center"><sub>带文档自身页面标签的嵌套书签</sub></td>
</tr>
</table>

---

## 像桌上卡片一样整理页面

打开 **整理页面** 就能同时看到每一页：
- **选中页面：** 点击、<kbd>⌘</kbd>-点击或 <kbd>⇧</kbd>-点击。
- **修改它们：** 旋转、删除、插入空白页、从其他文件插入页面、前后移动。
- **随时撤销：** <kbd>⌘Z</kbd>，然后保存。

<p align="center">
  <img src="docs/images/pdfcraft-organize.png" alt="整理页面网格，展示示例文档的缩略图，其中三页被选中，上方为页面工具栏" width="100%">
  <br>
  <sub>整理页面，三页被选中，上方工具栏显示页面工具。</sub>
</p>

<table>
<tr>
<td width="50%" valign="top">

**撤销历史一路到底。** 每次变更都是历史中的一步，可以前后遍历。编辑菜单会显示这一步的名称（比如"撤销旋转页面"），保存后撤销仍然有效。

**你可以信任的保存方式：**
- *增量保存：* 原始字节一字不差地保留。
- *原子保存：* 文件先写入临时副本，再替换原文件。
- *独立验证：* 每次 CI 运行都用 qpdf 独立检查。

当打开的文档标签超出窗口宽度时，用鼠标滚轮或触控板滚动标签栏，或用其水平滚动条。打开或切换到某个文档时会自动将其标签滚入视野。

未保存的文档在标签上会显示一个小点，关闭或退出前会提示，不会让任何东西丢失。每分钟自动保存一次。如果 PdfCraft 意外退出，下次打开时会提议恢复你的工作。加密文档在磁盘上保持加密状态。

</td>
<td width="50%" valign="top"><img src="docs/images/pdfcraft-split.png" alt="拆分文档对话框覆盖在整理视图上，设置为每页一个文件，报告将从 13 页生成 13 个文件"><br><sub>拆分文档：每页一个文件，生成 13 个文件。</sub></td>
</tr>
</table>

## 合并不丢失任何东西

**合并文件** 可将任意数量的 PDF 合并成一个。每个文件会获得一个书签，其原有书签嵌套在下方。

**提取** 将选中的页面复制到新文档。**拆分** 按每 *n* 页拆分，或在你选定的页面前拆分文档。

过程中没有东西会悄悄消失：
- 链接和命名目标会重连到复制过来的页面；
- 表单字段保持可交互；
- 图层保持各自的开关默认值；
- 附件一并带走。

合并后文档的每一页都与其来源像素级一致。

```sh
pdfcraft-cli combine report.pdf appendix.pdf --out combined.pdf
pdfcraft-cli extract report.pdf --pages 1,3,5-8 --out highlights.pdf
pdfcraft-cli split   report.pdf --every 10 --out-dir parts/
```

---

## 打开受保护文档并尊重其规则

PdfCraft 完整实现了 PDF 标准安全处理器：
- 每个版本，从 40 位 RC4 到 AES-256；
- 用户密码和所有者密码，包括用 SASLprep 规范化的 Unicode 密码；
- 加密过滤器和仅附件加密。

作者设置了限制的文档会显示明确的提示，PdfCraft 会尊重它们的权限。输入所有者密码后限制解除。对加密文档的编辑以相同密钥加密保存。

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/pdfcraft-properties.png" alt="文档属性对话框的描述标签页，可编辑的标题、作者、主题和关键词，还有安全、字体和高级标签页"><br><sub>文档属性，描述标签页</sub></td>
<td width="50%" valign="top">

**文档属性** 显示：
- 文档的标题、作者、主题和关键词，可以编辑；
- 使用的字体及每种是否嵌入；
- PDF 版本、页面尺寸、标签、字段、图层和附件；
- 完整的安全信息：加密方式、是用哪个密码打开的，以及每项权限。

</td>
</tr>
</table>

## 评论、表单、图层和附件

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-forms.png" alt="交互表单页面，高亮显示文本字段、复选框、单选按钮、列表和签名字段，字段面板列出全部 13 个字段及其值"></td>
<td width="50%"><img src="docs/images/pdfcraft-layers.png" alt="审阅和标注页面，包含高亮、形状、墨迹和 DRAFT 水印下的 APPROVED 印章，层面板显示草稿水印和仅打印注释"></td>
</tr>
<tr>
<td valign="top"><b>表单</b>：每个字段及其当前值、字段高亮，复选框、单选按钮、列表和签名都按作者的设计呈现。</td>
<td valign="top"><b>图层</b>：切换可选内容的开关，页面立即重新渲染。<b>评论</b> 以串接对话的形式呈现，<b>附件</b> 可以打开或保存。</td>
</tr>
</table>

## 扫描页面，信任之前先把文字读回来

**扫描 & OCR ▸ 识别文字** 可以将扫描件转为可搜索文本 &mdash; 当前页、一个范围，或文件夹内的批量文件转为可搜索副本 &mdash; 支持读取前的可选清理（自动旋转、矫正倾斜、去噪、二值化；文字框会映射回原扫描件），还可接入第二个引擎：安装了 Tesseract 就会和内置引擎一起使用，按你的策略合并结果。可搜索结果作为一个可撤销的步骤应用；**可编辑文本** 输出则会打开 **OCR 验证界面**，每个词以引擎置信度着色，可疑词一键修正，修正、用户词典和对区域或页面重新 OCR 都在确认写入新文档之前完成。**扫描 & OCR ▸ 纠正已识别文字** 可以在识别结果应用之前审阅纠正。

<p align="center">
  <img src="docs/images/pdfcraft-ocr-verify.png" alt="OCR 验证界面：一张扫描的便签，每个识别到的词以其置信度颜色框出，信息栏报告平均置信度 95% 和一个低置信度词，下方是置信度图例及阈值" width="100%">
  <br>
  <sub>OCR 验证界面：按置信度给词语上色 &mdash; 图例说明阈值 &mdash; 在任何结果应用之前进行审阅和纠正。</sub>
</p>

---

## 每个工具，一个快捷键即可唤起

按 <kbd>⌘K</kbd> 搜索所有工具和命令，或浏览 **所有工具** 目录。仍在开发中的工具会标注其预计发布的里程碑。

<table>
<tr>
<td width="50%"><img src="docs/images/pdfcraft-palette.png" alt="命令面板搜索 'page'，列出页面网格、页面标签、旋转页面、插入页面、删除页面、提取页面等，每个都标注所属工具"></td>
<td width="50%"><img src="docs/images/pdfcraft-tools.png" alt="PdfCraft 欢迎首页，显示推荐工具、最近文件、隐私说明，侧边栏有完整的工具目录"></td>
</tr>
<tr>
<td align="center"><sub><kbd>⌘K</kbd> 命令面板</sub></td>
<td align="center"><sub>欢迎首页和所有工具目录</sub></td>
</tr>
</table>

---

## 随处运行，数据归你

- **原生支持 macOS、Windows、Linux 和 FreeBSD**，同时通过 WebAssembly **在浏览器中运行**，代码全部来自同一个 Rust 代码库。Windows 提供 x64、x86 和 ARM64 构建（Windows on ARM，无需模拟）；每个 ARM64 变更都在 CI 的 ARM64 硬件上测试。
- **设计即隐私。** 文档永远不离开你的机器。没有账号，没有遥测，没有云端处理。
- **引擎优先。** 解析、渲染和编辑都在可复用的库 crate 中。界面只是最上层可替换的一层。
- **可脚本化。** `pdfcraft-cli` 工具（参见 [也为智能体而造](#也为智能体而造)）覆盖了检查、渲染、提取文字、编辑、合并、提取页面和拆分。健壮性测试扫过的就是和应用同一个引擎。

```sh
pdfcraft-cli info  form.pdf                                  # JSON 格式的文档结构
pdfcraft-cli text  paper.pdf --page 3                        # 按阅读顺序的文本
pdfcraft-cli edit  in.pdf --rotate 1,2:90 --delete 5 --title "Q3" --out out.pdf
```

---

## 也为智能体而造

每一项引擎功能都可以不通过 GUI 访问，通过一张 JSON Schema 描述的工具表：打开、检查、将页面渲染为 PNG、提取和搜索文本、旋转、删除、移动和插入页面、编辑书签和页面标签、添加/回复/重设样式/删除评论（只需命名短语即可高亮）、列出和填写表单字段、用密码加密、设置元数据、撤销和重做、保存、合并、提取和拆分。三个入口共用这张表：

- **`pdfcraft-cli run`**，用于一次性调用和 JSON 脚本：

  ```sh
  pdfcraft-cli tools                                        # 每个工具及其 JSON Schema
  pdfcraft-cli run text_find doc=1 query=invoice            # key=value；值按 JSON 解析
  pdfcraft-cli run --script review.json                     # 例如 comment_add {"type": "highlight", "find": "total due"}
  pdfcraft-cli run --script steps.json --root ./work        # 一次会话中的多步操作
  pdfcraft-cli run --script steps.json --report             # 一份 JSON 文档：每步包含编号、工具、状态、结果或错误
  ```

  使用 `--root` 后，脚本步骤读取或写入的每个文件都限制在该目录内，包括某一步用 `"out"` 保存的 PNG（脚本本身可从任意位置读取）。

- **MCP 服务器**，面向 Claude 等 AI 智能体。**需主动启用：** PdfCraft 不会自己启动它，也不会打开任何网络端口。它只在智能体运行 `pdfcraft-cli mcp` 时启动，通过 stdin/stdout 通信，智能体断开后即停止。要启用它，将其加入智能体的 MCP 配置：

  ```json
  { "mcpServers": { "pdfcraft": { "command": "pdfcraft-cli", "args": ["mcp", "--root", "/path/to/your/pdfs"] } } }
  ```

  `--compact` 可以缩小智能体需要读取的工具列表：`tools/list` 返回约十个核心工具，加上 `tool_search` 和 `tool_call`，后者可以找到并运行所有其他工具，这样列表消耗的 token 少得多。每个工具仍然正常工作。

  `--root` 把智能体可读写的每个文件限制在一个目录。如果构建时根本不想包含服务器，可以使用 `cargo build -p pdfcraft-cli --no-default-features`。

- **Rust API**（`pdfcraft_automation::Automation::call`），用于嵌入式集成。

编辑操作在内存中保持可撤销状态，直到调用 `doc_save`。保存到同一文件时会追加增量更新，原始字节得以保留，写入是原子的。未保存的更改永远不会被静默丢弃。

### 驱动应用本身

用 `pdfcraft --control 4242 --control-token-file ~/.pdfcraft-token` 启动桌面应用，智能体就能看到并操作真正的界面：带标签和位置的 widget 树（来自无障碍树）、点击、输入、按键、命令、视图选项和截图。这也是默认关闭的。它只监听 loopback 地址，每个连接必须出示应用写入令牌文件的随机令牌，只有你能读取这个文件。

请把令牌文件放在只有你能写入的文件夹。`pdfcraft-cli ui` 会拒绝以下令牌文件：不是常规文件，或组用户、其他用户可读 —— 在 macOS、Linux 和 FreeBSD 上通过文件权限检查（应用以 mode 600 写入），在 Windows 上通过所有者和访问列表检查（应用写入的列表只包含你和 SYSTEM）。端口来自你自己的 `--control` 参数，没有任何文件能把令牌发到另一个用户的监听器。在 Windows 上 cmd.exe 不会展开 `~`，请使用 `%USERPROFILE%\.pdfcraft-token`。

```sh
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token inspect query=rotate      # 查找 widget
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token click label="Organize pages"
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token key key=K modifiers='["command"]'
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token command id=comment.square   # 选工具，然后绘制：
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token click x=400 y=300 hold=true
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token move x=600 y=420
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token release
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token screenshot --out window.png
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token resize width=1200 height=800
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token focus label="Read"
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token inspect focused=true
pdfcraft-cli ui --control 4242 --control-token-file ~/.pdfcraft-token quit
```

`ui.panel` 用于打开、关闭或调整侧边面板尺寸：`{"panel":"tools"|"side","open":true|false,"width":320}`。
`tools` 是工具面板，`side` 是工具条打开的面板（重新打开时显示上次打开的那个）。
`width` 限制在面板允许范围内（工具面板 240–520，侧边面板 260–520 点）。`ui.dock.reset`
重置侧边面板：左侧工具面板打开，宽度为默认值。控制通道直接接受这些
方法；`ui.command` 也接受 `{"id":"ui.panel","params":{...}}`。已保存偏好记录工具面板的
位置、打开的面板及其宽度。无效请求返回错误而不改变
文档或面板状态。


`resize` 请求原生窗口内尺寸（逻辑点为单位，每个维度必须在 320 到 8192 之间）；窗口管理器可能会调整。`state` 报告观测到的 `window.width`、`window.height` 和 `window.pixels_per_point`。`focus` 接受一个 widget `id` 或唯一的可聚焦 `label`；后续的 `key` 请求会遍历或激活实际 widget。`inspect` 包含可聚焦性信息，接受 `focused` 过滤器。`quit` 不接受参数：干净文档正常退出，未保存的编辑或输入会触发已有的保存/不保存/取消提示，并返回 `quitting: false, needs_confirmation: true`。它永远不会静默丢弃工作。窗口调整大小和退出应用仅支持原生应用。

---

## 构建架构

PdfCraft 是一个 Cargo 工作区，由聚焦的 crate 组成，分层设计使核心永远不依赖 UI：

| Crate | 作用 |
|---|---|
| `pdfcraft-filters` | 所有 PDF 流过滤器（Flate、LZW、ASCII85、RunLength、predictors），编解码，属性测试覆盖 |
| `pdfcraft-crypt` | 标准安全处理器：RC4、AES-128/256、修订版 2–6、权限 |
| `pdfcraft-cos` | PDF 对象层：宽容解析、修复、写时复制编辑、增量和完整写入 |
| `pdfcraft-organize` | 页面操作、合并/提取/拆分、书签、页面标签、文档信息 |
| `pdfcraft-fonts` | 字体度量和编码，用于生成外观 |
| `pdfcraft-annot` | 评论：笔记、文本标注、形状、墨迹和文本框的构建器和外观流；回复、状态、编辑 |
| `pdfcraft-forms` | 交互表单：字段模型、用重新生成的外观填充、清除表单 |
| `pdfcraft-render` | 渲染、检查和按阅读顺序提取文本 |
| `pdfcraft-engine` | 前端统一入口：会话、编辑、撤销、保存、工具目录 |
| `pdfcraft-automation` | 智能体控制：无头工具表、`pdfcraft-cli run`，以及可选的 MCP 服务器 |
| `pdfcraft-ui-egui` | 桌面和网页界面 |

**质量关卡。** 每次变更都通过相同的自动化检查：
- 格式化，Clippy 警告视为错误；
- 200 多个单元测试、属性测试和 UI 测试；
- crate 分层规则和 WebAssembly 构建检查；
- 资产许可证审计。

在此之上，两组实际文件扫描运行：
- **打开和渲染：** 983 个 pdf.js 测试文件中，963 个干净打开并渲染，0 次崩溃。
- **打开-编辑-保存往返：** 958 个成功。

输出会与独立实现对照验证：每次 CI 运行都对 hayro 和 qpdf，按需
对整个语料库运行 poppler（`cargo xtask text-oracle`）。

PdfCraft 是干净空间实现。它的行为来自 ISO 32000 规范和黑盒观察，
从不复制其他人的代码。每个图标、字体和图片都有开源许可，列在
[ATTRIBUTION.md](ATTRIBUTION.md) 中。

## 快速上手

构建需要 Rust 1.95 或更高版本。

```sh
git clone https://github.com/storytold/pdfcraft
cd pdfcraft
cargo xtask models                                # 获取扫描 & OCR 需要的 OCR 模型（正式构建已包含）
cargo run --release -p pdfcraft -- some.pdf     # 桌面应用
cargo xtask demo-pdf                              # 构建本文截图使用的示例 PDF
cargo xtask screenshots                           # 重新生成本 README 中的每一张截图
```

界面语言在 **菜单 → 编辑 → 偏好设置…** 中选择（macOS 上是 Command-逗号，
其他平台 Ctrl-逗号，也可在没有打开文档时设置；自动跟随系统语言；
详见 [docs/localization.md](docs/localization.md)）并保存。日语覆盖命令、
对话框、面板和键盘快捷键。命令搜索接受翻译后的标签、
英文标签和稳定的命令 id；文件名、PDF 内容、作者名、自定义
动作名和引擎或操作系统报告的错误详情保持原有文字。

日文字体来自 [craft-fonts](https://github.com/storytold/craft-fonts)，一个可选的构建
输入，每个正式版都会包含。要用它们来构建（日语界面文字，以及编辑后 PDF 中的日文字体）：

```sh
git clone https://github.com/storytold/craft-fonts ../craft-fonts
CRAFT_FONTS_DIR=../craft-fonts cargo run --release -p pdfcraft -- some.pdf
```

每个 [GitHub 发布版本](https://github.com/storytold/pdfcraft/releases) 都有 macOS、
Windows、Linux（AppImage、Flatpak、`.deb`、`.rpm` 和 tarball）、FreeBSD 和网页的现成构建；参见
[下载](#下载)。在 Gentoo 上，社区 [::snakebyte
overlay](https://github.com/switch87/snakebyte-overlay) 将 Linux 发布包打包为
`app-text/pdfcraft-bin`（非 PdfCraft 团队维护）：

```sh
eselect repository add snakebyte git https://github.com/switch87/snakebyte-overlay.git
emaint sync -r snakebyte
echo 'app-text/pdfcraft-bin ~amd64' >> /etc/portage/package.accept_keywords/pdfcraft
emerge --ask app-text/pdfcraft-bin
```

日志、环境变量和其他开发说明在 [docs/development.md](docs/development.md) 中。

## 发展路线

PdfCraft 还很年轻，正在快速前进。目标是打造一个工作台，让你查看、整理、标注、填写、
签署和编辑 PDF，覆盖专业和日常工作流。

**客观地说它现在的状态（2026 年 10 月）：** PdfCraft 处于 **alpha 阶段**。大部分必要的离线 PDF 功能
都已具备某种形态（[docs/target-app-parity.md](docs/target-app-parity.md) 跟踪的功能中 57%，核心必需品 94%）。
日常工作（查看、评论、填写和签署表单、整理页面）就绪度约 55%；
跨所有专业工作流约 49%；只需要基本功能的人约 66%。每个日常工作流都能完成，
但转换和分享还比较薄弱：没有 Office 文档转 PDF，.docx 导出会丢失布局。

- **今天好用的：** 查看和搜索；整理、合并和拆分；大多数类型的评论；填写和创建表单（带沙箱 JavaScript）；密码、红action 和数据清洗；基础数字签名；打印；无障碍检查器；通过 CLI 和 MCP 的智能体控制。
- **仍在借鉴的：** 页面目前由 `hayro` crate 绘制，我们自己的渲染器还在构建中。
- **薄弱或缺失的：** 可靠编辑现有文字（尤其是中日韩和从右到左文字）、拉丁脚本以外的 OCR、Office 文档导入导出、签名令牌和在线长期验证、预检和 PDF/X/UA、网页构建中的打印、物理打印机还原度、以及完整的 XFA 表单。
- **加固中：** 模糊测试仍在恶意文件上发现崩溃和挂起；每个问题都用回归测试修复。质量还没有与同类产品并排基准测试。

**接下来按优先级：** Office 文档转 PDF 和能保持布局的 .docx 导出、已报告的 bug 和中文界面字体、
对抗参考渲染器的还原度测试工具、编辑现有内容，然后是专业工作流（OCR、Office 格式、预检、签名、无障碍标签）和 1.0 打磨。

总结在 **[ROADMAP.md](ROADMAP.md)**；按维度和领域的完整评估在 [docs/target-app-parity.md](docs/target-app-parity.md)，
排名优先的差距在 [docs/gaps.md](docs/gaps.md)，里程碑在 [docs/roadmap.md](docs/roadmap.md)。

---

## 下载

**第一次接触 PdfCraft？** 从 [getartcraft.com 上的 PdfCraft 页面](https://getartcraft.com/apps/pdfcraft) 下载。那是最简单的安装方式。

**需要特定的构建或格式？** 在 GitHub 上，[最新发布版](https://github.com/storytold/pdfcraft/releases/latest) 列出了下面所有构建，
[所有发布版](https://github.com/storytold/pdfcraft/releases) 有早期版本和发布说明。文件名中的 `<ver>` 是版本号，`SHA256SUMS.txt`
列出了每个文件的校验和。

### Windows

| 构建 | 安装程序 | 便携版 |
|---|---|---|
| x64（64 位 Intel/AMD） | `pdfcraft-<ver>-windows-x64.msi` | `pdfcraft-<ver>-windows-x64-portable.zip` |
| arm64（Snapdragon 和其他 ARM PC） | `pdfcraft-<ver>-windows-arm64.msi` | `pdfcraft-<ver>-windows-arm64-portable.zip` |
| x86（32 位） | `pdfcraft-<ver>-windows-x86.msi` | `pdfcraft-<ver>-windows-x86-portable.zip` |

安装程序和可执行文件已签名。

便携版 zip 可从任意文件夹运行，包括 U 盘。其 `portable.txt` 让设置、日志和崩溃恢复保存在
`pdfcraft.exe` 旁边的 `PdfCraftData` 文件夹中，不会写入 `%APPDATA%`；删除该文件就会使用
正常的每用户文件夹。Windows 不会自动把便携版注册为默认 PDF 应用，因为它什么都不注册；
`portable.txt` 里有 PowerShell 命令，用来为你的用户注册它，以及如何撤销注册。

MSI 默认只为你的账号安装，无需管理员权限。在第一页选择"这台计算机上的所有人"，
或在提升权限的终端传入 `ALLUSERS=1`，即可为所有用户安装。它会在 PDF 文件右键菜单添加
"用 PdfCraft 编辑"和"在 PdfCraft 中合并文件"（选中多个 PDF：它们会在运行中的 PdfCraft 的
合并文件标签中打开），并在资源管理器图片（.png .jpg .jpeg .tif .tiff .gif .bmp .jp2 .j2k .jpx）
右键菜单添加"用 PdfCraft 创建 PDF…"（Windows 11 在"显示更多选项"下面），不改变默认打开应用。
要无桌面快捷方式的无人值守部署（需要提升终端传入 `ALLUSERS=1` 才能为所有用户安装）：

```powershell
msiexec /i "pdfcraft-<ver>-windows-x64.msi" /qn /norestart INSTALLDESKTOPSHORTCUT=0
```

| 属性 | `=0` 时排除 |
|---|---|
| `INSTALLDESKTOPSHORTCUT` | 桌面快捷方式 |
| `INSTALLPDFCONTEXTMENU` | PDF 文件上的"用 PdfCraft 编辑"和"在 PdfCraft 中合并文件" |
| `INSTALLIMAGECONTEXTMENU` | 图片上的"用 PdfCraft 创建 PDF…" |

首次安装时三项全部开启。升级时保持已安装版本的设置：存在的快捷方式或菜单条目会保留，
缺失的（安装时排除、或有人删除的桌面快捷方式）继续缺失，无需再次传入。命令行传入的值始终优先：
`=1` 恢复、`=0` 移除。从还没有某菜单的版本升级（0.6.0 及更早版本没有 PDF 菜单，
0.2.1 及更早版本没有图片菜单）会像首次安装一样添加该菜单。请使用与你架构匹配的 MSI。
不支持覆盖每用户安装。

要安装到默认 `ArtCraft\PdfCraft` 以外的文件夹，在欢迎页修改路径（输入或浏览…）
或在命令行传入：`INSTALLFOLDER="D:\Apps\PdfCraft"`。它会按第一页选择的用户安装
（所有人用命令行传 `ALLUSERS=1`）。升级时保持已安装版本的文件夹，除非命令行指定其他路径。

**锁定校验和，不要只锁版本。** 同一版本的候选发布版共享 MSI 版本号
（MSI 版本号只有数字，所以 1.2.3-rc.1 和 1.2.3 都是 1.2.3），安装程序允许同一版本的 MSI
静默替换已安装的版本。两个不同的 `0.7.1` MSI 无法通过版本号区分，所以如果你的部署工具
会检查文件，请锁定 `SHA256SUMS.txt` 中的 SHA-256 值（`Get-FileHash <file> -Algorithm SHA256`）。

**签名身份。** Windows MSI 和两个可执行文件通过 Azure Trusted Signing 签名，
证书颁发给 `Learning Machines Inc`（美国佐治亚州亚特兰大）。macOS 应用和命令行工具
使用 Developer ID `Learning Machines LLC (DJ6XS33FX8)` 签名并公证。MSI 在已安装应用
中显示的发布者是 `Learning Machines LLC`。

### macOS

| 构建 | 文件 | 备注 |
|---|---|---|
| 通用应用（Apple 硅 + Intel） | `pdfcraft-<ver>-macos-universal.dmg` | 已签名并公证；`PdfCraft.app/Contents/MacOS/pdfcraft-cli` 是命令行工具 |
| 通用命令行工具 | `pdfcraft-cli-<ver>-macos-universal.zip` | 已签名并公证 |

### Linux

| 格式 | x86_64 | aarch64 (ARM64) | 备注 |
|---|---|---|---|
| AppImage | `pdfcraft-<ver>-linux-x86_64.AppImage` | `pdfcraft-<ver>-linux-aarch64.AppImage` | 随处运行；用 [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) 自更新（`.zsync` 文件） |
| Flatpak | `pdfcraft-<ver>-linux-x86_64.flatpak` | `pdfcraft-<ver>-linux-aarch64.flatpak` | 沙箱；`flatpak install --user <file>` |
| Debian/Ubuntu | `pdfcraft-<ver>-linux-x86_64.deb` | `pdfcraft-<ver>-linux-aarch64.deb` | |
| Fedora/RHEL/openSUSE | `pdfcraft-<ver>-linux-x86_64.rpm` | `pdfcraft-<ver>-linux-aarch64.rpm` | |
| Tarball | `pdfcraft-<ver>-linux-x86_64.tar.gz` | `pdfcraft-<ver>-linux-aarch64.tar.gz` | 解压到任意位置 |
| 命令行工具 | `pdfcraft-cli-<ver>-linux-x86_64.tar.gz` | `pdfcraft-cli-<ver>-linux-aarch64.tar.gz` | 仅 `pdfcraft-cli`（及可选的 MCP 服务器），用于服务器、CI 和智能体 |

RISC-V（riscv64）构建仅以 tarball 形式提供：`pdfcraft-<ver>-linux-riscv64.tar.gz` 和
`pdfcraft-cli-<ver>-linux-riscv64.tar.gz`。它们是交叉编译的，需要 glibc 2.39 或更新
（Ubuntu 24.04+、Debian 13+）。

所有其他 Linux 构建需要 glibc 2.35 或更新
（Ubuntu 22.04+、Debian 12+、Fedora 36+、RHEL 10）。

### FreeBSD

当前预构建 FreeBSD 发布包需要 FreeBSD 15.1 或更新。它们使用共享的 FreeBSD 15.1-STABLE
发布目标构建；旧版 FreeBSD 不支持这些二进制。

| 构建 | 文件 |
|---|---|
| x86_64 | `pdfcraft-<ver>-freebsd-x86_64.tar.gz` |

### Web（WebAssembly）

| 构建 | 文件 | 备注 |
|---|---|---|
| 静态站点 | `pdfcraft-web-<ver>.zip` | 在现代浏览器中运行；可放在任意静态服务器上 |

---

## Crafting 应用家族

PdfCraft 是 **Crafting 应用家族** 之一：由
[ArtCraft](https://getartcraft.com/) 团队打造的免费开源创意工具，每一个都从零用 Rust 编写，
每一个都能独立运行。

| | 应用 | 用途 | 代码 | 了解更多 |
|:-:|---|---|---|---|
| <img src="https://raw.githubusercontent.com/storytold/photocraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.photocraft.png" alt="" width="32" height="32"> | **PhotoCraft** | 图像编辑：图层、遮罩、文字和真正的 PSD 文件 | [GitHub](https://github.com/storytold/photocraft) | [官网](https://getartcraft.com/apps/photocraft) |
| <img src="https://raw.githubusercontent.com/storytold/vectorcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.vectorcraft.png" alt="" width="32" height="32"> | **VectorCraft** | 矢量插画 | [GitHub](https://github.com/storytold/vectorcraft) | [官网](https://getartcraft.com/apps/vectorcraft) |
| <img src="https://raw.githubusercontent.com/storytold/filmcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.filmcraft.png" alt="" width="32" height="32"> | **FilmCraft** | 视频编辑、调色和音效 | [GitHub](https://github.com/storytold/filmcraft) | [官网](https://getartcraft.com/apps/filmcraft) |
| <img src="https://raw.githubusercontent.com/storytold/lightcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.lightcraft.png" alt="" width="32" height="32"> | **LightCraft** | 照片图库和 RAW 后期处理 | [GitHub](https://github.com/storytold/lightcraft) | [官网](https://getartcraft.com/apps/lightcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pdfcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.pdfcraft.png" alt="" width="32" height="32"> | **PdfCraft** | 阅读、整理和加密 PDF | [GitHub](https://github.com/storytold/pdfcraft) | [官网](https://getartcraft.com/apps/pdfcraft) |
| <img src="https://raw.githubusercontent.com/storytold/effectcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.effectcraft.png" alt="" width="32" height="32"> | **EffectCraft** | 动态图形和视觉特效 | [GitHub](https://github.com/storytold/effectcraft) | [官网](https://getartcraft.com/apps/effectcraft) |
| <img src="https://raw.githubusercontent.com/storytold/designcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.designcraft.png" alt="" width="32" height="32"> | **DesignCraft** | 页面排版和出版 | [GitHub](https://github.com/storytold/designcraft) | [官网](https://getartcraft.com/apps/designcraft) |
| <img src="https://raw.githubusercontent.com/storytold/figcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.figcraft.png" alt="" width="32" height="32"> | **FigCraft** | 界面设计和原型制作 | [GitHub](https://github.com/storytold/figcraft) | [官网](https://getartcraft.com/apps/figcraft) |
| <img src="https://raw.githubusercontent.com/storytold/wordcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.wordcraft.png" alt="" width="32" height="32"> | **WordCraft** | 文字处理和文档 | [GitHub](https://github.com/storytold/wordcraft) | [官网](https://getartcraft.com/apps/wordcraft) |
| <img src="https://raw.githubusercontent.com/storytold/soundcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.soundcraft.png" alt="" width="32" height="32"> | **SoundCraft** | 音频录制和编辑 | [GitHub](https://github.com/storytold/soundcraft) | [官网](https://getartcraft.com/apps/soundcraft) |
| <img src="https://raw.githubusercontent.com/storytold/deckcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.deckcraft.png" alt="" width="32" height="32"> | **DeckCraft** | 演示文稿和幻灯片 | [GitHub](https://github.com/storytold/deckcraft) | [官网](https://getartcraft.com/apps/deckcraft) |
| <img src="https://raw.githubusercontent.com/storytold/cadcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.cadcraft.png" alt="" width="32" height="32"> | **CADCraft** | 计算机辅助设计 | [GitHub](https://github.com/storytold/cadcraft) | [官网](https://getartcraft.com/apps/cadcraft) |
| <img src="https://raw.githubusercontent.com/storytold/gridcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.gridcraft.png" alt="" width="32" height="32"> | **GridCraft** | 电子表格和数据 | [GitHub](https://github.com/storytold/gridcraft) | [官网](https://getartcraft.com/apps/gridcraft) |
| <img src="https://raw.githubusercontent.com/storytold/texturecraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.texturecraft.png" alt="" width="32" height="32"> | **TextureCraft** | 3D 纹理绘制 | [GitHub](https://github.com/storytold/texturecraft) | [官网](https://getartcraft.com/apps/texturecraft) |
| <img src="https://raw.githubusercontent.com/storytold/craft-anything/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.craft-anything.png" alt="" width="32" height="32"> | **Craft Anything** | 看透任意软件的工作原理，然后打造自己的 | [GitHub](https://github.com/storytold/craft-anything) | [官网](https://getartcraft.com/apps/craft-anything) |
| <img src="https://raw.githubusercontent.com/tangency-labs/solidcraft/main/assets/icons/app/linux/exports/hicolor/64x64/apps/io.tangencylabs.solidcraft.png" alt="" width="32" height="32"> | **SolidCraft** | 参数化 3D CAD by Tangency Labs（社区应用） | [GitHub](https://github.com/tangency-labs/solidcraft) | |

还有 [**ArtCraft**](https://getartcraft.com/) 本身，我们为想要真正掌控的艺术家打造的 AI 图片和视频工作室。

<br>

<p align="center">
  <a href="https://discord.gg/artcraft"><img alt="加入 ArtCraft Discord 社区" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<h3 align="center">来和我们一起创造</h3>

<p align="center">
  我们的 Discord 是各种艺术家聚集的地方：画画的、拍视频的、剪辑的、做排版的，
  还有还在摸索自己喜欢做什么的。分享你正在做的东西、
  寻求帮助、告诉我们哪里坏了，或者告诉我们你希望这些工具能做什么。
  无论你的媒介是什么、入行多久，都欢迎你来。
</p>

<p align="center">
  <a href="https://discord.gg/artcraft"><b>discord.gg/artcraft</b></a> ·
  <a href="https://getartcraft.com/">getartcraft.com</a> ·
  <a href="https://getartcraft.com/apps">Crafting 应用家族</a> ·
  <a href="https://getartcraft.com/apps/pdfcraft">PdfCraft</a>
</p>

---

## 许可证和署名

PdfCraft 以 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双许可证发布，由你选择。
版权所有 (c) 2026 ArtCraft 团队和 PdfCraft 贡献者。所需声明见 [NOTICE](NOTICE)。

内置的字体、图标、图片和其他资产保留各自的开源许可；每一项都与
作者、来源和许可一同列在 [ATTRIBUTION.md](ATTRIBUTION.md) 中。发布构建还嵌入
[craft-fonts](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md) 的日文字体
（SIL Open Font License 1.1）。

[`docs/brand/`](docs/brand/) 中的 ArtCraft 名称、文字标志和图形标志是
ArtCraft 团队的商标，不受本许可证覆盖。它们只能未经修改地使用，且仅作为
本仓库和 PdfCraft 的一部分，遵守 [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)。
Fork 和修改版本必须移除它们。

<p align="center">
  <a href="https://getartcraft.com/"><img alt="ArtCraft" src="docs/brand/artcraft-mark.svg" width="28"></a><br>
  <sub>由 <a href="https://getartcraft.com/">ArtCraft</a> 团队和社区制作。</sub>
</p>

工具面板默认在左侧，也可以通过偏好设置 ▸ 工具面板位置切换到右侧。工具条固定在右边缘，
打开它旁边的侧边面板。拖动面板内边缘可调整宽度；宽度会被记住。F4 显示或隐藏侧边面板，
Shift+F4 显示或隐藏工具面板（也可在视图菜单中切换）；视图 ▸ 重置侧边面板恢复默认布局。
