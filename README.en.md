<div align="center">

<img src="assets/logo.svg" width="88" height="88" alt="TDSF Terminal Agent" />

# TDSF Terminal Agent

**The AI works in your real terminal.**

The visible AI terminal · Visible execution · Trusted approvals · Observable sessions · One integrated workspace

<p>
  <a href="https://github.com/harryopo/tdsf-terminal-agent/releases"><img src="assets/readme/platform-windows.svg" width="252" height="80" alt="Windows — 10 &amp; 11, installer (x64)" /></a>
  <a href="https://github.com/harryopo/tdsf-terminal-agent"><img src="assets/readme/platform-macos.svg" width="252" height="80" alt="macOS — From source" /></a>
  <a href="https://github.com/harryopo/tdsf-terminal-agent"><img src="assets/readme/platform-linux.svg" width="252" height="80" alt="Linux — From source" /></a>
</p>

[Documentation](#development) · [Releases](https://github.com/harryopo/tdsf-terminal-agent/releases) · [GitHub](https://github.com/harryopo/tdsf-terminal-agent) · [Community](#community-and-partnerships) · [Demo](#demo-video)

<img src="assets/readme/badges.svg" width="760" alt="Apache-2.0 · Tauri 2 · Rust · 25 tools · Local offline knowledge · Windows x64" />

<a href="website/assets/product-hero.png"><img src="assets/readme/hero-shot.jpg" width="100%" alt="TDSF Terminal Agent window: remote file tree, a live SSH terminal and the AI agent panel" /></a>

<sub>Screenshot from a development build · <a href="README.md">中文</a></sub>

</div>

## Major update · TDSF 1.0.3 RC3

**Thank you for waiting.** We took the time to work through the moments that matter in a Linux lab. What happens when you mistype a command, switch terminals during an approval, or need to explain a failed service using its actual output?

**[Download the Windows x64 preview](https://github.com/harryopo/tdsf-terminal-agent/releases/download/windows-1.0.3-rc.3/TDSF-Terminal-Agent_1.0.3-rc.3_x64-setup.exe)** · [Release notes and SHA-256](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) · [Watch the demo](#demo-video)

| In the lab | What to try in RC3 |
| --- | --- |
| Writing commands | Browse suggestions for the current fragment. Click a correction to edit the command, then decide when to run it. |
| Diagnosing a service | Search local references and use 10 built-in skills, including journal triage and disk space versus inode checks. |
| Learning by doing | Run one teaching card at a time and discuss the result. Check the terminal when a command outcome is uncertain. |
| Switching terminals | Review approvals and output in the originating session. Inspect evidence in chat and token usage trends in Settings. |
| Reading unfamiliar output | Look up text locally first. Click AI translation to send the selection to your configured model. |

**Try it** on a practice machine in Teaching mode. Ask “Help me tell whether the disk is full or the filesystem has run out of inodes. Give me one step at a time and wait for the output.”

> RC3 is a manual download. Save your work and verify the checksum before installing. Commands run with your account's privileges. Start in a practice environment.

## Download and source

**Windows x64** · [1.0.3 RC3 preview](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) · [Previous public release v0.9.2](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/v0.9.2) · [Installation](#installation-windows-x64)

**Public source** · The technical overview below describes GitHub main. RC3 is a separate Windows build. GitHub's automatic source archives contain the public snapshot and cannot fully reproduce the installer. [Changelog](CHANGELOG.md#unreleased) · [Report an issue](https://github.com/harryopo/tdsf-terminal-agent/issues)

## Demo video

https://github.com/user-attachments/assets/098ef676-e903-4aeb-a0f9-24dfb33f9f5e

[Watch the full-resolution video](https://harryopo.github.io/tdsf-terminal-agent/assets/video/demo.mp4)

## Community and partnerships

Scan with QQ or search for group **1070316594** to share Linux lab exercises, discuss troubleshooting, or report problems.

<a href="website/assets/qq-group.png"><img src="website/assets/qq-group.png" width="168" height="168" alt="Scan with QQ to join the TDSF group 1070316594"></a>

For partnerships, course development, or a demo, message the team in the group or email <2239868923@qq.com>.

## Contents

- [What it is](#what-it-is)
- [Core capabilities](#core-capabilities)
- [Four interaction modes](#four-interaction-modes)
- [Tool catalog (25)](#tool-catalog-25)
- [Safety boundary](#safety-boundary)
- [Architecture](#architecture)
- [Installation (Windows x64)](#installation-windows-x64)
- [Automatic updates](#automatic-updates)
- [Development](#development)
- [Repository layout](#repository-layout)
- [Promo site maintenance](#promo-site-maintenance)
- [Privacy and data](#privacy-and-data)
- [License and origin](#license-and-origin)

---

## What it is

TDSF brings the Linux terminal, file tree, editor, and operations agent into one workspace. Ask the agent to explain an error, troubleshoot a service, or guide you through a command one step at a time with actual terminal output.

| Work in context | Review execution | Learn by doing |
| --- | --- | --- |
| Connect a local, WSL, or SSH session and browse or edit files | See the command in the terminal, decide whether to approve requests, and inspect the output | Run one command card at a time, then explore the result |

## Core capabilities

### Agent runtime

- A single `main` agent driven by [Strands Agents](https://github.com/strands-agents/sdk-python). **The tool registry is the single source of truth** for implementation, schema and policy, and a gate keeps the parameters the model sees identical to the ones the code accepts.
- **25 registered tools** ([full catalog](#tool-catalog-25)).
- **Observe mode removes write-capable tools from the schema** — the model cannot call a tool it never received.
- Provider retries are owned by one component, so a single 429 does not fan out into dozens of requests.

### SSH server management

- Pure-Rust SSH client (russh) with password and public-key authentication. **Credentials live in the Windows credential store**, never in the repository.
- **TOFU host-key verification**: unknown hosts raise an approval prompt; a changed key raises a man-in-the-middle warning, with an option to clear that host's stale entries and re-trust after you verify it.
- Multiple terminal tabs in one workspace each hold **their own independent connection**; closing a tab releases the session it exclusively owned.
- SFTP browsing and editing, drag-and-drop upload from the file explorer, and a remote tree that follows the current session's working directory.
- Local, remote and dynamic (SOCKS5) port forwarding.
- A live server monitor (CPU, memory, disk, network, processes) collected over the SSH channel without occupying the agent.

### Terminal, editor and everyday tooling

- Local PTY / WSL / SSH terminals share one xterm.js render pool; split panes; per-workspace tab sets.
- **Command prediction**: bundled spec index, carapace parameter completion, curated Chinese tldr descriptions and the remote shell's own command set. Parameter completion is throttled, so it does not spawn a process per keystroke. Static flags work without any install; to suggest branches, files and services that actually exist **on the server**, install the completion component there once from Settings → 通用 (General) → 远端补全组件.
- CodeMirror 6 editor with LSP and remote file editing, snippets, and selection translation that resolves against the built-in dictionaries offline — the AI translation button is what additionally asks your configured model for a richer explanation.

### Local knowledge retrieval

- Indexes documents already present in the local data directory or imported by you; the entry count depends on the machine.
- Retrieval runs entirely locally: SQLite **FTS5** keyword search plus **sqlite-vec** semantic search (fastembed / BGE-small-zh, 512 dimensions), fused with RRF.
- Reasoning still uses the model provider you configure; knowledge retrieval itself sends nothing out.

### Workspaces, sessions and memory

- **A workspace is the isolation unit**: the agent only sees the environment of the workspace its conversation belongs to, so a command meant for host A cannot land on host B.
- Conversations are isolated per workspace. Session summaries and successful troubleshooting cases can be stored locally with a workspace tag and recalled by later conversations in that workspace.

## Four interaction modes

The UI offers four modes. **Permissions** are decided by three sidecar modes (observe / confirm / auto, defaulting to confirm); teaching is the observe permission set plus a teaching flag.

| Mode | What the agent may do | Typical use |
|------|----------------------|-------------|
| **Observe** | Read-only analysis; write-capable tools are absent from the schema | Production inspection |
| **Confirm** *(default)* | Full toolset; recognised read-only queries run directly, anything unknown or state-changing goes through an approval card | Day-to-day operations, human in the loop |
| **Auto** | Low-risk (L0–L2) runs directly; L3/L4 still require approval | Trusted environment |
| **Teach** | Observe permissions plus the teaching flow; one command card at a time, nothing executed by the backend | Classroom / self-paced learning |

In teaching mode, explanations follow a fixed section contract (concepts and principles → path breakdown → design philosophy → worked examples → pitfalls → exercise). Each action becomes a command card; the command reaches the visible terminal only when you press Run, and the lesson continues after the real output returns.

## Tool catalog (25)

| Group | Tools |
|-------|-------|
| Execution and observation | `ssh_command` · `get_terminal_output` · `suggest_command` · `python_run` · `ask_user` |
| Remote files | `read_remote_file` · `write_remote_file` |
| Operations | `service_manage` · `package_manage` · `firewall_manage` · `security_audit` · `performance_analyze` · `network_diagnose` · `inspect_processes` · `analyze_logs` |
| Evidence and review | `assess_confidence` · `search_history` · `config_diff` · `backup_restore` · `todo_write` |
| Knowledge and skills | `knowledge_search` · `knowledge_get_doc` · `skill_invoke` · `save_skill` |
| Sessions | `ssh_list_sessions` |

Teaching mode is not a 26th tool: it intercepts the tools above and returns a structured single-step command card, which the terminal then really executes.

## Safety boundary

The following section describes the public source. See the [RC3 release notes](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) for changes in the preview and the [changelog](CHANGELOG.md#unreleased) for main.

- **Impact levels**: current classification emits L0 / L2 / L3 / L4 (L1 is kept for compatibility); unknown commands fail closed, and compound commands are assessed segment by segment.
- **Hard denylist**: catastrophic operations are blocked outright, with no "approve anyway" path.
- **Reading credentials requires consent**: commands such as `cat ~/.ssh/id_rsa` or `head /etc/shadow` are raised to L3 approval on both the SSH and Python paths — the credential path list has exactly one owner shared by both channels.
- **Per-session FIFO**: the next approval card is not shown until the previous command has returned from SSH.
- **Circuit breaker**: up to 50 tool calls per turn; three consecutive failures for one tool trips the breaker.
- **Exit codes reported honestly**: read-only / low-risk commands may be marked completed with a non-zero code, while retaining the actual `exit_code`, `stderr` and an explanation. State-changing failures remain errors; missing exit codes are indeterminate, not invented successes.
- **Output redaction** filters known credential patterns before they enter model context and logs; the configured API key is no longer written to disk in plaintext. Redaction is not a confidentiality guarantee: review attachments and output before sending.
- **No silent channel switches**: a write operation is never moved to the background because "no terminal is visible" — only read-only commands may be rerouted, and the reroute is stated in the payload.

Risk classification and approval are not an OS sandbox. Local `python_run` uses a Python subprocess; setting its working directory does not restrict all filesystem or network access. Execution retains the current account's permissions.

## Architecture

```
React 19 frontend   (agent panel, terminals, workspaces, editor)
      │  Tauri invoke / events
      ▼
Rust shell          (PTY · SSH · SFTP · tunnels · human-typing engine · sidecar supervisor)
      │  JSON-RPC over stdio
      ▼
Python sidecar      (Strands agent · tool registry · approvals · knowledge · evidence)
```

| Layer | Stack |
|-------|-------|
| Desktop shell | Tauri 2 (Rust) |
| Frontend | React 19 · TypeScript · Vite · Tailwind CSS v4 · zustand · xterm.js · CodeMirror 6 |
| SSH / PTY | russh · russh-sftp · portable-pty · keyring |
| Agent runtime | Python sidecar with Strands Agents (DeepSeek, Zhipu, Qwen, Moonshot, Doubao, Ollama, custom OpenAI-compatible endpoints) |
| Knowledge | SQLite FTS5 + sqlite-vec (512-dim) + RRF |

## Installation (Windows x64)

The shipping artifact is a **Windows x64 NSIS installer** (per-user install, no administrator rights required).

1. Download `TDSF-Terminal-Agent_1.0.3-rc.3_x64-setup.exe` from the [RC3 release page](https://github.com/harryopo/tdsf-terminal-agent/releases/tag/windows-1.0.3-rc.3) and find its SHA-256 in the corresponding release notes.
2. Verify the checksum before running it:

   ```powershell
   Get-FileHash '.\TDSF-Terminal-Agent_1.0.3-rc.3_x64-setup.exe' -Algorithm SHA256
   ```

3. Run the installer. It fetches the Microsoft WebView2 bootstrapper only when WebView2 is missing.
4. Open **Settings → AI Models**, add an API key for a model provider, then create a workspace (local, WSL or SSH).

The installer is not Authenticode-signed yet, so SmartScreen may show an unknown-publisher warning on first run; verify the SHA-256 checksum before continuing.

## Automatic updates

**RC3 is a manual download only.** The automatic update channel remains on v0.9.2. The following applies to signed updates.

- One check about 8 seconds after start-up, then at most once per day. The check only retrieves the release manifest from GitHub and uploads no local data.
- When an update exists, a chip appears in the status bar. **No modal dialog interrupts you.**
- Downloading and installing both need an explicit click, and the dialog states the package size first (it is a full installer, not a delta).
- Update packages are minisign-signed and verified before installation; the private signing key is not shipped with the installer.
- Installation is refused while an approval is waiting or a turn is still running, and your session is left untouched. A normal install closes things down in order: cancel the turn → disconnect this window's SSH sessions → close terminals → stop language servers → stop the sidecar.

## Development

The development setup uses Node.js 24, as in CI, and the pinned pnpm 11.24.0. Use Rust 1.90 or later and Python 3.11 or later. The sidecar Python range is in `src-tauri/sidecar/pyproject.toml` and the agent runtime pin is in `src-tauri/sidecar/STRANDS_RUNTIME_VERSION`.

```bash
pnpm install --frozen-lockfile
pnpm tauri:dev
```

On Windows you can also double-click `启动.bat` in the repository root. The development build uses a different application identifier and data directory, so it never overwrites released settings or sessions.

| Command | Purpose |
|---------|---------|
| `pnpm typecheck` / `pnpm lint` | Type and static checks |
| `pnpm test` | Frontend unit tests (vitest) |
| `pnpm test:python` | Sidecar tests (pytest: agent, tools, safety policy, knowledge) |
| `cargo test` (in `src-tauri/`) | Rust side: PTY / SSH / filesystem / system boundaries |
| `pnpm probe:ui` | Real-window UI gate: control hit areas, clipping and alignment measured over CDP |
| `pnpm probe:dialog` / `probe:ssh` / `probe:ipc` | Dialog geometry, SSH session reaping, IPC method allowlist |
| `pnpm check:release-version` | Verifies the five version declarations match |
| `pnpm build:win` | Version check → sidecar packaging and smoke test → NSIS installer |

Official updates use numeric `vX.Y.Z` tags. CI prepares the installer, update signature and manifest for review before publication. RC3 uses a separate Windows preview tag.

## Repository layout

```
src/                React frontend (modules/ by feature: ai, terminal, ssh, explorer, editor…)
src-tauri/
  src/              Rust shell: pty / ssh / sftp / tunnel / lsp / sidecar supervisor
  sidecar/          Python agent runtime (strands_backend/ + tools/ + knowledge/)
  sidecar/tests/    pytest suite
  capabilities/     Tauri permission sets
  tauri.*.conf.json release / dev / per-platform configuration
scripts/            build and data-generation scripts; probe/ holds the real-window gates
website/            promo page (deployed to GitHub Pages; source/asset index in website/README.md)
site/               brand site (source for tdsf.hengwork.cn; mint theme, auto zh/en)
assets/             logo sources and the README screenshot banner
.github/workflows/  CI (frontend / Python / Rust on three platforms) · release · Pages
```

## Promo site maintenance

Live: <https://harryopo.github.io/tdsf-terminal-agent/> (English: [/en/](https://harryopo.github.io/tdsf-terminal-agent/en/)).

- **Source location**: the `website/` directory at the repository root — part of this repository, unrelated to `src/` or `src-tauri/`. Full file/asset index: [website/README.md](website/README.md).
  - `index.html` — Chinese home page (`/`)
  - `en/index.html` — English home page (`/en/`)
  - `style.css`, `script.js` — shared by both pages
  - `assets/` — logo, hero product shot `product-hero.png`, demo video `video/demo.mp4` and its poster `video/poster.png`
- **Deployment**: `.github/workflows/pages.yml` uploads the whole `website/` directory to GitHub Pages on **a push to `main` that touches `website/**`** — there is **no build step**. The repository's Settings → Pages source must be "GitHub Actions". Changes usually go live within 1–3 minutes (CDN cache).
- **Local preview**: open `website/index.html` directly (relative paths work), or run `npx serve website` and visit `/` and `/en/`.
- **What triggers a deploy**: only files under `website/`. Changes to `src/` or `src-tauri/` never affect the promo page.
- **Asset requirements**: hero shot around 2178×1340; the demo video must be encoded with `-movflags +faststart` (otherwise browsers wait for the whole file before playing); crop the poster to 16:9.
- **Keep both languages in sync**: the two pages are structurally identical — update them together.
- **Note**: if you have several worktrees or branches, the `website/` inside them may not be what is live. Trust `main`; verify with `git show origin/main:website/index.html`.

## Privacy and data

Network uses include your configured model service, SSH hosts you add, GitHub update checks and downloads, and the WebView2 bootstrapper when needed. Webpage previews and user-initiated knowledge imports or crawling also access selected websites or sources; see [PRIVACY.md](PRIVACY.md).

Conversations, workspace configuration and the knowledge base stay in the local data directory. Your model provider can receive the conversation, the selected workspace context and the tool results needed to answer — review terminal output and attachments before sending sensitive information to a cloud model. See [PRIVACY.md](PRIVACY.md) for details.

Uninstalling does not delete workspaces, skills or application data you created; remove those directories and saved credentials manually when a complete local reset is required.

## License and origin

TDSF builds on the open-source Terax AI v0.8.6 terminal and adds SSH workspaces, an operations agent with visible execution, and a Linux teaching workflow. The project is licensed under Apache-2.0. [Terax AI v0.8.6](https://github.com/crynta/terax-ai/tree/v0.8.6) · [NOTICE](NOTICE) · [LICENSE](LICENSE)
