<div align="center">

<img src="assets/tdsf-readme-hero.jpg" width="100%" alt="TDSF Terminal Agent 实机界面：Linux 终端、SSH 文件树与 Agent 面板" />

<a href="https://github.com/harryopo/tdsf-terminal-agent/releases/tag/v0.9.2"><img src="https://img.shields.io/badge/Download-Windows%20x64%20v0.9.2-34D399?style=for-the-badge&logo=windows&logoColor=0B1220" alt="Download Windows x64 v0.9.2" /></a>
<a href="#实机演示"><img src="https://img.shields.io/badge/Demo-2%3A54%20Video-1F6FEB?style=for-the-badge&logo=youtube&logoColor=white" alt="Watch demo" /></a>
<a href="https://harryopo.github.io/tdsf-terminal-agent/"><img src="https://img.shields.io/badge/Website-GitHub%20Pages-21262D?style=for-the-badge&logo=github&logoColor=white" alt="Project website" /></a>
<a href="#开发指南"><img src="https://img.shields.io/badge/Source-Dev%20Guide-21262D?style=for-the-badge&logo=github&logoColor=white" alt="Run from source" /></a>

<img src="https://img.shields.io/github/v/release/harryopo/tdsf-terminal-agent?style=flat-square&color=34D399&label=release" alt="release" />
<img src="https://img.shields.io/badge/Platform-Windows%20x64-1F6FEB?style=flat-square&logo=windows&logoColor=white" alt="platform Windows x64" />
<img src="https://img.shields.io/github/license/harryopo/tdsf-terminal-agent?style=flat-square&color=238636" alt="license" />
<img src="https://img.shields.io/github/actions/workflow/status/harryopo/tdsf-terminal-agent/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" />
<img src="https://img.shields.io/github/stars/harryopo/tdsf-terminal-agent?style=flat-square" alt="stars" />
<img src="https://img.shields.io/github/forks/harryopo/tdsf-terminal-agent?style=flat-square" alt="forks" />
<img src="https://img.shields.io/github/last-commit/harryopo/tdsf-terminal-agent?style=flat-square&label=last%20commit" alt="last commit" />

<sub><a href="README.en.md">English</a> · 简体中文</sub>

</div>

> **版本与安全边界**：当前公开发布安装版为 **v0.9.2**（本地 / WSL / SSH 基础工作流与精简离线知识库）；主线中尚未打包的终端回读、远程文件审批、Python 风险识别等改动见 [更新记录](CHANGELOG.md#unreleased)。风险识别与审批是辅助决策，**不是操作系统沙箱**，本地命令仍以当前账户权限运行。

## 下载与源码

**安装版 · Windows x64 v0.9.2** 提供本地、WSL 和 SSH 工作区、基础 Agent 工作流及精简离线知识库。这是预稳定版，版本内容和 SHA-256 见发布说明。 [发布说明](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/v0.9.2) · [安装步骤](#安装windows-x64)

**源码 · GitHub main** 下文介绍主线源码的运维、审批和教学能力。主线中的后续安全修复与功能变化见更新记录。 [未发布变更](CHANGELOG.md#unreleased) · [反馈问题](https://github.com/harryopo/tdsf-terminal-agent/issues)

## 实机演示

https://github.com/user-attachments/assets/098ef676-e903-4aeb-a0f9-24dfb33f9f5e

[观看高清原片](https://harryopo.github.io/tdsf-terminal-agent/assets/video/demo.mp4)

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
- **开源可核验**：源码以 Apache-2.0 协议公开，保留提交历史、Release 安装包、实机演示与更新记录；当前公开发布版为 v0.9.2，尚未进入安装包的主线改动在更新记录中单独标注。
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
- CodeMirror 6 编辑器 + LSP、远程文件编辑、命令片段库；选词翻译默认查内置词典（离线，不联网），点一次「AI 补全释义」才会调用你配置的模型补一条更详细的解释。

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

未发布源码已补齐终端回读等工具的调用卡，并移除聊天里的附加证据区与固定核验尾注；后台取证、写后验证和安全审批保留。对话框右下角的「置信度」按钮打开运行记录浮窗，可查看、搜索当前会话的运行流程、对话与工具证据，并经确认导出脱敏 JSON 到本机。记录为有界摘要，不是完整持久审计，也不提供经过校准的正确概率；分享日志前仍须人工检查。上述调整尚未进入现有安装包。

## 安全边界

最新的远程文件审批、Python 风险识别与 SSH 转发隔离修复尚未打进现有安装包，见 [未发布变更](CHANGELOG.md#unreleased)。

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

1. 从 [Releases](https://github.com/harryopo/tdsf-terminal-agent/releases) 下载 `TDSF.Terminal.Agent_<版本>_x64-setup.exe`，并在对应发行说明中查看 SHA-256。
2. 运行前先核对校验值：

   ```powershell
   Get-FileHash '.\TDSF.Terminal.Agent_<版本>_x64-setup.exe' -Algorithm SHA256
   ```

3. 双击安装。只有在系统缺少 Microsoft WebView2 时，安装器才会去下载它。
4. 打开 **设置 → 模型**，填入一个模型服务的 API Key，然后新建工作区（本地 / WSL / SSH）开始使用。

安装包目前未做 Authenticode 代码签名，Windows SmartScreen 首次运行可能提示"未知发布者"；核对 SHA-256 后再决定是否继续。

## 自动更新

自 **0.9.0** 起，已安装的正式版会自己发现新版本：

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

最新源码还修复了 Agent 工具卡的实时 SSH 回显接线：折叠时继续按调用身份收集，后台 stdout/stderr 分别显示，可见终端标为合流。结构化失败结果保留回显和退出码，已拒绝、已取消与结果未确认分别标示；未取得退出状态不冒充完成。这些改动尚待重建安装包与原生验收，不表示当前下载版已包含。

源码已移除可能留存丢弃输入和目录路径的旧终端调试缓冲，并防止已结束的审批/提问被迟到列表快照重新显示；正常输入、目录跟随和待办恢复保持不变。这两项也尚未打入下载版，不代表手动输入抖动已经修复。

源码中的审批与提问卡会显示答复提交中并暂时禁用重复操作；只有身份与预期状态匹配的后端回执才算答复被接受。提交失败会保留卡片与原回答，允许重试答复而不重发命令；迟到失败不能恢复已结束的请求。会话免审显示标记也只在批准被接受且原归属仍为当前聊天时更新。此处改动仅针对 sidecar `needs_you` 答复链，尚未打入下载版；审批被接受不等于命令执行完成。

中心 SSH 执行器的审批在调用、聊天和目标身份精确匹配时显示在原工具卡中，折叠工具详情不会隐藏审批按钮。当前聊天内未能关联工具的请求以及提问仍保留可答复的兜底区域，其他聊天的请求继续隔离；卡片位置变化不会丢失拒绝附言或提交状态。目标仅显示已知会话，不猜主机；后台审批与执行规则不变，此项也尚未打入下载版。

发布流程：推一个 `v*` 标签 → CI 构建带签名的安装包与更新清单，落成**草稿** Release → 验收后手动发布。清单只解析已发布的版本，所以在点"发布"之前，客户端查不到它。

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
website/            宣传页（部署到 GitHub Pages）
assets/             Logo 与 README 实机横幅
.github/workflows/  CI（前端 / Python / Rust 三平台） · 发布 · Pages
```

## 隐私与数据

主要联网用途包括调用你配置的模型服务、连接你添加的 SSH 主机、检查与下载 GitHub 更新，以及安装器按需下载 WebView2。网页预览、主动导入或抓取知识还会访问你选择的网站或来源；联网边界见 [PRIVACY.md](PRIVACY.md)。

会话记录、工作区配置与知识库都存放在本机数据目录；模型提供方会收到对话内容、被选中的工作区上下文以及回答所需的工具结果 —— 向云端模型发送敏感信息前，请先检查终端输出与附件。细节见 [PRIVACY.md](PRIVACY.md)。

卸载不会自动删除你创建的工作区、技能与应用数据；需要彻底清理时请手动删除对应目录与保存在系统里的凭据。

## 许可与来源

本项目在开源终端项目的架构基础之上开发完善。上游为 Terax AI v0.8.6，TDSF 增加了 SSH 工作区、可见执行的运维 Agent 与 Linux 教学流程。项目采用 Apache-2.0。 [Terax AI v0.8.6](https://github.com/crynta/terax-ai/tree/v0.8.6) · [NOTICE](NOTICE) · [LICENSE](LICENSE)
