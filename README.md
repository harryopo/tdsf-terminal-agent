<div align="center">

<img src="assets/tdsf-readme-hero.jpg" width="100%" alt="TDSF Terminal Agent 实机界面：Linux 终端、SSH 文件树与 Agent 面板" />

<a href="https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3"><img src="https://img.shields.io/badge/Windows%20x64-1.0.3%20RC3%20Preview-5FE3C0?style=for-the-badge&logo=windows&logoColor=0B1220" alt="Windows x64 1.0.3 RC3 预发布" /></a>
<a href="#实机演示"><img src="https://img.shields.io/badge/Demo-2%3A54%20Video-1F6FEB?style=for-the-badge&logo=youtube&logoColor=white" alt="Watch demo" /></a>
<a href="https://harryopo.github.io/tdsf-terminal-agent/"><img src="https://img.shields.io/badge/Website-GitHub%20Pages-21262D?style=for-the-badge&logo=github&logoColor=white" alt="Project website" /></a>
<a href="#开发指南"><img src="https://img.shields.io/badge/Source-Dev%20Guide-21262D?style=for-the-badge&logo=github&logoColor=white" alt="Run from source" /></a>

<img src="https://img.shields.io/github/v/release/harryopo/tdsf-terminal-agent?style=flat-square&color=5FE3C0&label=auto%20update" alt="release" />
<img src="https://img.shields.io/badge/Platform-Windows%20x64-1F6FEB?style=flat-square&logo=windows&logoColor=white" alt="platform Windows x64" />
<img src="https://img.shields.io/github/license/harryopo/tdsf-terminal-agent?style=flat-square&color=238636" alt="license" />
<img src="https://img.shields.io/github/actions/workflow/status/harryopo/tdsf-terminal-agent/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" />
<img src="https://img.shields.io/github/stars/harryopo/tdsf-terminal-agent?style=flat-square" alt="stars" />
<img src="https://img.shields.io/github/forks/harryopo/tdsf-terminal-agent?style=flat-square" alt="forks" />
<img src="https://img.shields.io/github/last-commit/harryopo/tdsf-terminal-agent?style=flat-square&label=last%20commit" alt="last commit" />

<sub><a href="README.en.md">English</a> · 简体中文</sub>

</div>

## 重磅更新 · TDSF 1.0.3 RC3

**让大家久等了。** 从上一版到现在，我们反复打磨了一堂 Linux 实训课里最常见的几个瞬间。命令敲错了，能不能先看懂再改？切到另一个终端，刚才的审批还跟着原来的会话吗？服务启动失败，下一步讲解能不能说清依据？我们希望把这些细节做扎实，再把新版本交到大家手里。

**[下载 Windows x64 预发布安装包](https://github.com/harryopo/tdsf-terminal-agent/releases/download/windows-1.0.3-rc.3/TDSF-Terminal-Agent_1.0.3-rc.3_x64-setup.exe)** · [完整更新与 SHA-256](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) · [看实机演示](#实机演示) · [加入 QQ 群](#社区与合作)

| 实训时遇到的问题 | RC3 可以怎么帮你 |
| --- | --- |
| 命令拼错，或不记得参数 | 查看片段提示和用途。用方向键挑选，点击纠错建议只回填，由你决定是否执行。 |
| 服务没起来，日志又很长 | 结合知识库和 10 个内置 Skill，按服务、时间范围梳理日志，检查磁盘空间与 inode。 |
| 想弄懂每一步 | 教学模式一次给一张命令卡。运行后结合真实回显继续讲解，结果不确定时可回看终端。 |
| 同时管理多个终端 | 审批、执行与回显按会话区分。对话右下角可查看运行依据，设置页可查 Token 用量趋势。 |
| 读不懂英文输出 | 先查离线词典，需要时点击「AI 翻译」把选区交给已配置的模型。 |

**试一试**　连接练习机，选择教学模式，输入「教我判断磁盘空间不足，还是 inode 用完了。每次只给一步，等我执行后再解释。」对照两次输出，看看为什么磁盘还有空间却可能无法新建文件。

> RC3 仅供手动下载，不通过自动更新推送。安装前请保存工作并核对校验值。审批和风险提示无法隔离系统权限，请先在练习环境中试用。

## 下载与源码

**Windows x64**　[1.0.3 RC3 预发布](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) · [上一公开版 v0.9.2](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/v0.9.2) · [安装步骤](#安装windows-x64)

**公开源码**　下文的技术细节以 GitHub main 为准。RC3 是单独构建的 Windows 安装包，发布页自动生成的源码归档对应公开仓库快照，无法完整复现该安装包。[主线更新记录](CHANGELOG.md#unreleased) · [反馈问题](https://github.com/harryopo/tdsf-terminal-agent/issues)

## 实机演示

https://github.com/user-attachments/assets/098ef676-e903-4aeb-a0f9-24dfb33f9f5e

[观看高清原片](https://harryopo.github.io/tdsf-terminal-agent/assets/video/demo.mp4)

## 社区与合作

用 QQ 扫码，或搜索群号 **1070316594**。欢迎分享 Linux 实训案例、交流运维经验，也欢迎反馈问题。

<a href="website/assets/qq-group.png"><img src="website/assets/qq-group.png" width="168" height="168" alt="用 QQ 扫码加入 TDSF 交流群 1070316594"></a>

商务合作、课程共建或产品演示，欢迎在群内私信团队，或发邮件至 <2239868923@qq.com>。

## 目录

- [这是什么](#这是什么)
- [亮点速览](#亮点速览)
- [教学落地与开源](#教学落地与开源)
- [核心能力](#核心能力)
- [四档交互](#四档交互)
- [工具清单（25 个）](#工具清单25-个)
- [安全边界](#安全边界)
- [架构](#架构)
- [安装（Windows x64）](#安装windows-x64)
- [自动更新](#自动更新)
- [开发指南](#开发指南)
- [仓库结构](#仓库结构)
- [宣传页维护](#宣传页维护)
- [隐私与数据](#隐私与数据)
- [许可与来源](#许可与来源)

---

## 这是什么

TDSF 将 Linux 终端、文件树、编辑器和运维 Agent 放进同一个工作区。你可以让 Agent 解释报错、协助排查服务，也可以在教学模式中逐条运行命令，从实际输出理解下一步。

| 操作现场 | 执行与审批 | 运维实训 |
| --- | --- | --- |
| 连接本地、WSL 或 SSH 会话，浏览和编辑文件 | 查看送入终端的命令，在审批卡上决定是否批准，并核对实际回显 | 每步运行一张命令卡，结合本步结果继续学习 |

## 亮点速览

| 能力 | 说明 |
| --- | --- |
| **可控执行** | 观察 / 确认 / 自动三档权限，未知命令与状态变更逐条审批；风险分级、凭据读取提级、哈希链审计与熔断，写操作不静默改道。 |
| **教学实训** | 教学档一次只给一张命令卡，由学习者本人执行，真实输出返回后再进入下一步；讲解覆盖原理、路径、设计、示例、易错点与练习，Agent 不代替学生跑完。 |
| **远程连接** | 纯 Rust SSH/SFTP，多标签页各占独立连接，支持密钥与系统密钥库、TOFU 主机校验、端口转发、远程文件编辑与服务器资源监控。 |
| **本地检索** | SQLite FTS5 关键词与 sqlite-vec 向量双路召回，RRF 融合排序；文档导入与知识检索在本机完成，检索过程不外发。 |
| **终端补全** | xterm.js 真实回显、分屏与输出高亮，内置命令索引、参数补全、中文短说明与远端命令集，CodeMirror 编辑器与命令片段库。 |
| **运行取证** | 25 个注册工具以注册表为 Schema 唯一真源，运行记录、工具证据与审批决策可查，确认后可导出脱敏 JSON。 |

## 教学落地与开源

TDSF 源于深圳信息职业技术大学 Linux 运维相关课程的真实实训需求，把“教师演示—学生跟随—真实回显—逐步纠错”的过程收进同一个终端工作区，以教学试用与自学练习为主要使用场景，并依据试用反馈持续迭代。

- **适合教学机房与自学**：教学档叠加在观察权限之上，一次一张命令卡，降低误操作对整机的影响，也让每一步都对应真实输出。
- **开发记录**　公开仓库保留提交历史、许可、演示和更新记录。安装包功能范围请查看[对应版本说明](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3)。
- **站在成熟终端之上**：项目基于 Terax AI v0.8.6 架构扩展，新增 SSH 工作区、可见执行的运维 Agent 与 Linux 教学流程，许可见 [NOTICE](NOTICE)。

## 核心能力

### Agent 运行时

- 单一 `main` Agent，由 [Strands Agents](https://github.com/strands-agents/sdk-python) 驱动；**工具注册表是实现、Schema 与策略的唯一真源**，模型看到的参数与代码接收的参数由门禁钉住一致。
- 共 **25 个注册工具**（[完整清单](#工具清单25-个)）。
- **观察档在 Schema 层移除写类工具**：模型拿不到的工具，也就调不出来。
- 模型侧退避收敛为一个主人（`retry_policy`），一次 429 不会放大成几十次请求。

### SSH 服务器管理

- 纯 Rust SSH 客户端（russh），支持密码与公钥认证；**凭据存入 Windows 系统密钥库**，不落仓库。
- **TOFU 主机密钥校验**：首次连接的新主机弹审批；密钥与已知记录不一致时给中间人告警，并支持"核对后清除本机这一台的旧记录再信任"。
- 同一个工作区可以开多个终端标签页，**每个标签页各占一条独立连接**，互不串台；关闭标签页时释放它独占的会话。
- SFTP 浏览与编辑、从资源管理器拖拽上传文件、远程文件树跟随当前会话的工作目录。
- 本地转发 / 远程转发 / 动态转发（SOCKS5）三类端口转发。
- 服务器实时监控（CPU、内存、磁盘、网络、进程）直接走 SSH 通道采集，不占用 Agent 的对话。

### 终端、编辑器与效率

- 本地 PTY / WSL / SSH 终端共用一套 xterm.js 渲染池，支持分屏；工作区各自独立的标签页集合。
- **终端输出高亮**：默认增强可识别的代码、配置、参数列表与诊断输出，保留原生 ANSI 颜色和复制文本，不对活动输入行或全屏终端程序着色。
- **命令预测**：内置 spec 索引、carapace 参数补全、短中文说明与 tldr 兜底释义，外加远端 shell 自身的命令集；带节流的参数补全，不会为每个按键起一个进程。静态参数不装也有；要提示**服务器上真实存在**的分支、文件名、服务名，先连接 SSH，再在「设置 → 终端预测 → 远端补全组件」里点「刷新」，选择那台服务器安装组件。检测异常不会缓存为“未安装”，安装期间该卡片的刷新按钮暂时禁用。
- CodeMirror 6 编辑器 + LSP、远程文件编辑、命令片段库；选词翻译默认查内置词典（离线，不联网），点击模型翻译按钮后才会调用你配置的模型。

### 本地知识检索

- 索引本机数据目录中已有或由你导入的文档，条目数量取决于这台设备实际装了什么。
- 浏览面板分为「内置知识」与「我的知识」，分类统计覆盖所选库全部条目，并支持分页加载；文档导入只写入「我的知识」，不合并或覆盖内置库。
- 检索全程在本地完成：SQLite **FTS5** 关键词 + **sqlite-vec** 向量语义（fastembed / BGE-small-zh，512 维），两路结果用 RRF 融合。
- Agent 的推理仍由你配置的模型服务完成；知识检索本身不外发。

### 工作区、会话与记忆

- **工作区是隔离单元**：Agent 只看到当前对话所属工作区的环境，不会把 A 服务器的命令打进 B。
- 对话按工作区隔离；会话摘要与成功排障案例可按工作区标签存在本地，供同一工作区之后的对话检索召回。

## 四档交互

界面上有四档。**权限**由 sidecar 的三种模式决定（观察 / 确认 / 自动，缺省为确认），教学档是在观察权限之上叠加一个教学标记：

| 档位 | Agent 能做什么 | 适用场景 |
|------|---------------|---------|
| **观察** | 只读分析，写类工具不出现在 Schema 里 | 生产巡检 |
| **确认**（默认） | 全量工具；可识别的只读查询直接执行，未知命令与状态变更逐条走审批卡 | 日常运维，人在回路 |
| **自动** | 低危（L0–L2）直接执行，L3/L4 仍需审批 | 可信环境 |
| **教学** | 观察权限 + 教学标记：一次只出一张命令卡，后端不代执行 | 课堂 / 自学 |

教学档的完整链路：讲解遵循固定板块（概念与原理 → 路径拆解 → 设计哲学 → 操作示例 → 易错点 → 练习），每讲到一个动作就生成一张命令卡；命令由你点 Run 送进可见终端，真实输出回传之后才继续下一步。

## 工具清单（25 个）

| 分类 | 工具 |
|------|------|
| 执行与观察 | `ssh_command` · `get_terminal_output` · `suggest_command` · `python_run` · `ask_user` |
| 远程文件 | `read_remote_file` · `write_remote_file` |
| 运维动作 | `service_manage` · `package_manage` · `firewall_manage` · `security_audit` · `performance_analyze` · `network_diagnose` · `inspect_processes` · `analyze_logs` |
| 证据与复盘 | `assess_confidence` · `search_history` · `config_diff` · `backup_restore` · `todo_write` |
| 知识与技能 | `knowledge_search` · `knowledge_get_doc` · `skill_invoke` · `save_skill` |
| 会话 | `ssh_list_sessions` |

教学模式不是第 26 个工具：它拦截上述工具调用，返回结构化的单步命令卡，由终端真实执行。

在 RC3 对话框右下角点击「置信度」，可查看当前会话的运行过程和工具证据。记录可能截断，不能当作正确率或完整审计日志。分享前请核对并移除敏感信息。

## 安全边界

下列内容介绍公开源码的安全设计。RC3 的实际变化见[预发布说明](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3)，主线改动见[更新记录](CHANGELOG.md#unreleased)。

- **影响分级**：当前判定产出 L0 / L2 / L3 / L4（L1 保留兼容）；未识别的命令按高风险处理，复合命令逐段拆开评估。
- **硬底线黑名单**：灾难性操作直接拦截，不提供"仍要审批"的入口。
- **凭据读取需要点头**：`cat ~/.ssh/id_rsa`、`head /etc/shadow` 这类读取凭据类文件的命令，无论走 SSH 还是 Python 通道都提到 L3 审批（凭据路径名单只有一份，两条通道共用）。
- **同会话先进先出**：上一条命令没有从 SSH 返回之前，不会弹出下一条审批卡。
- **熔断**：单次回合工具调用上限 50 次；同一工具连续失败 3 次熔断。
- **退出码如实上报**：只读 / 低风险命令的非零退出可标为调用完成，同时保留实际 `exit_code`、`stderr` 与含义说明；写操作非零仍判失败，未取回退出码判为不确定，不冒充成功。
- **输出脱敏**：对进入模型上下文和日志的已知凭据形状做过滤；API Key 不再明文落盘。脱敏不是保密保证，请在发送前检查附件与回显。
- **不静默换通道**：写操作不会因为"当前没有可见终端"就被应用自己改到后台执行；只有只读命令会改道，且改道事实写进返回载荷。

风险识别和审批不是操作系统沙箱。本地 `python_run` 使用 Python 子进程，工作目录设置不限制其全部文件或网络权限；运行权限仍来自当前账户。

## 架构

```
React 19 前端    （Agent 面板 · 终端 · 工作区 · 编辑器）
      │  Tauri invoke / 事件
      ▼
Rust 壳          （PTY · SSH · SFTP · 端口转发 · 打字机引擎 · sidecar 监管）
      │  JSON-RPC over stdio
      ▼
Python sidecar   （Strands Agent · 工具注册表 · 审批 · 知识检索 · 证据链）
```

| 层 | 选型 |
|----|------|
| 桌面壳 | Tauri 2（Rust） |
| 前端 | React 19 · TypeScript · Vite · Tailwind CSS v4 · zustand · xterm.js · CodeMirror 6 |
| SSH / PTY | russh · russh-sftp · portable-pty · keyring |
| Agent 运行时 | Python sidecar + Strands Agents（DeepSeek / 智谱 / 通义 / Kimi / 豆包 / Ollama / 自定义 OpenAI 兼容端点） |
| 知识检索 | SQLite FTS5 + sqlite-vec（512 维）+ RRF |

## 安装（Windows x64）

发布形态是 **Windows x64 NSIS 安装包**（当前用户级安装，不需要管理员权限）。

1. 从 [RC3 发布页](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) 下载 `TDSF-Terminal-Agent_1.0.3-rc.3_x64-setup.exe`，并在对应发行说明中查看 SHA-256。
2. 运行前先核对校验值：

   ```powershell
   Get-FileHash '.\TDSF-Terminal-Agent_1.0.3-rc.3_x64-setup.exe' -Algorithm SHA256
   ```

3. 双击安装。只有在系统缺少 Microsoft WebView2 时，安装器才会去下载它。
4. 打开 **设置 → AI 模型**，填入一个模型服务的 API Key，然后新建工作区（本地 / WSL / SSH）开始使用。

安装包目前未做 Authenticode 代码签名，Windows SmartScreen 首次运行可能提示"未知发布者"；核对 SHA-256 后再决定是否继续。

## 自动更新

**RC3 仅手动下载。** 自动更新通道仍指向 v0.9.2。以下机制适用于带更新签名的正式更新。

- 启动后约 8 秒检查一次，之后最多每 24 小时一次；检查只是拉取 GitHub Release 的更新清单，不上传任何本机数据。
- 有新版本时，窗口底部状态栏出现提示；**不会弹模态打断你**。
- 下载与安装都需要你点一下确认，弹窗会写明包体积（完整安装包，不是增量）。
- 更新包带 minisign 签名，安装前验签；签名私钥不随安装包分发。
- 有审批在等你回答、或 Agent 一轮还没跑完时，安装会被拒绝且不改动你的现场；正常安装前会依次收尾：取消本轮任务 → 断开本窗口 SSH → 关闭终端 → 停语言服务器 → 停 sidecar。

## 开发指南

开发环境使用与 CI 一致的 Node.js 24 和仓库锁定的 pnpm 11.24.0。Rust 最低 1.90，Python 最低 3.11。Sidecar 的 Python 版本范围见 `src-tauri/sidecar/pyproject.toml`，Agent 运行时版本见 `src-tauri/sidecar/STRANDS_RUNTIME_VERSION`。

```bash
pnpm install --frozen-lockfile
pnpm tauri:dev
```

Windows 下也可以直接双击仓库根目录的 `启动.bat`。开发版与正式版使用不同的应用标识与数据目录，互不覆盖。

| 命令 | 作用 |
|------|------|
| `pnpm typecheck` / `pnpm lint` | 类型与静态检查 |
| `pnpm test` | 前端单元测试（vitest） |
| `pnpm test:carapace` | 补全资源门禁测试（离线小样本） |
| `pnpm test:python` | sidecar 测试（pytest：Agent、工具、安全策略、知识检索；Windows 测试进程显式 UTF-8） |
| `cargo test`（在 `src-tauri/`） | Rust 侧：PTY / SSH / 文件系统 / 系统边界 |
| `pnpm probe:ui` | 真机界面门禁：通过 CDP 量已挂载窗口里的控件尺寸、裁切与对齐 |
| `pnpm probe:dialog` / `probe:ssh` / `probe:ipc` | 弹窗几何、SSH 会话回收、IPC 方法白名单的真机核对 |
| `pnpm check:release-version` | 校验五处版本号声明一致 |
| `pnpm fetch:carapace` / `pnpm check:carapace` | 恢复固定版本补全组件 / 校验本地资源大小与 SHA-256 |
| `pnpm build:win` | 版本校验 → 补全资源恢复与校验 → sidecar 打包与冒烟 → NSIS 打包及包内资源检查 |

直接运行 Tauri 构建前，也需先运行 `pnpm fetch:carapace`。缺失或损坏的资源会阻断构建，不会生成缺组件的安装包。源码中的维护修复列在 [Unreleased](CHANGELOG.md#unreleased)，不会自动改写已发布的安装包。

SSH 工具卡区分拒绝、取消、失败和结果未确认。批准命令只说明用户同意执行，实际结果仍要查看对应终端的回显与退出状态。回复审批失败时，先核对原卡片的状态，避免重复执行。

正式更新流程使用数字版本标签 `vX.Y.Z`。CI 生成安装包、更新签名和清单，经过验收后再公开。RC3 使用单独的 Windows 预发布标签。

## 仓库结构

```
src/                React 前端（modules/ 按功能分区：ai、terminal、ssh、explorer、editor…）
src-tauri/
  src/              Rust 壳：pty / ssh / sftp / tunnel / lsp / sidecar 监管
  sidecar/          Python Agent 运行时（strands_backend/ + tools/ + knowledge/）
  sidecar/tests/    pytest 套件
  capabilities/     Tauri 权限清单
  tauri.*.conf.json 正式 / 开发 / 各平台配置
scripts/            构建与资源生成脚本；probe/ 下是真机门禁
website/            宣传页（部署到 GitHub Pages；源码与素材索引见 website/README.md）
site/               品牌官网（tdsf.hengwork.cn 部署源；薄荷主题，按系统语言自动中英）
assets/             Logo 与 README 实机横幅
.github/workflows/  CI（前端 / Python / Rust 三平台） · 发布 · Pages
```

## 宣传页维护

线上地址：<https://harryopo.github.io/tdsf-terminal-agent/>（英文版在 [/en/](https://harryopo.github.io/tdsf-terminal-agent/en/)）。
源码、图片、视频素材与更新步骤的完整索引见 **[website/README.md](website/README.md)**。

- **源码位置**：仓库根目录 `website/`——`index.html`（中文）、`en/index.html`（英文）、`style.css`、`script.js`、`assets/`（首屏产品图、演示视频与封面、QQ 群二维码、logo）。
- **部署**：`.github/workflows/pages.yml` 在 **push 到 `main` 且改动 `website/**`** 时把整个目录原样上传，**没有构建步骤**；约 1–3 分钟生效（CDN 缓存）。
- **本地预览**：直接打开 `website/index.html`，或 `npx serve website` 后访问 `/` 与 `/en/`。
- **只有 `website/` 触发部署**；改 `src/`、`src-tauri/` 不会影响宣传页。素材规格与替换步骤见 [website/README.md](website/README.md)。

## 隐私与数据

主要联网用途包括调用你配置的模型服务、连接你添加的 SSH 主机、检查与下载 GitHub 更新，以及安装器按需下载 WebView2。网页预览、主动导入或抓取知识还会访问你选择的网站或来源；联网边界见 [PRIVACY.md](PRIVACY.md)。

会话记录、工作区配置与知识库都存放在本机数据目录；模型提供方会收到对话内容、被选中的工作区上下文以及回答所需的工具结果 —— 向云端模型发送敏感信息前，请先检查终端输出与附件。细节见 [PRIVACY.md](PRIVACY.md)。

卸载不会自动删除你创建的工作区、技能与应用数据；需要彻底清理时请手动删除对应目录与保存在系统里的凭据。

## 许可与来源

本项目在开源终端项目的架构基础之上开发完善。上游为 Terax AI v0.8.6，TDSF 增加了 SSH 工作区、可见执行的运维 Agent 与 Linux 教学流程。项目采用 Apache-2.0。 [Terax AI v0.8.6](https://github.com/crynta/terax-ai/tree/v0.8.6) · [NOTICE](NOTICE) · [LICENSE](LICENSE)
