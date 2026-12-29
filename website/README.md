# 宣传页（website/）源码与素材索引

线上地址：中文 <https://harryopo.github.io/tdsf-terminal-agent/> · 英文 <https://harryopo.github.io/tdsf-terminal-agent/en/>

`website/` 就是官网的**部署源**：任何合并进 `main` 且改动 `website/**` 的提交，都会由
`.github/workflows/pages.yml` 原样上传到 GitHub Pages（**没有构建步骤**）。

## 1. 先看这里：文件去哪找

| 想找什么 | 文件 / 目录 |
|---|---|
| 中文首页 | `website/index.html` |
| 英文首页 | `website/en/index.html` |
| 样式（设计变量、布局、响应式） | `website/style.css` |
| 交互（导航高亮、移动端菜单、滚动渐显、视频点击播放、首次访问自动选语言） | `website/script.js` |
| **平台卡（Windows / macOS / Linux）** | 两页 `#start` 区块顶部（`.platform-cards`，2026-12-29 同步品牌卡） |
| **首屏产品截图** | `website/assets/product-hero.png` |
| **演示视频 / 视频封面** | `website/assets/video/demo.mp4`、`website/assets/video/poster.png` |
| Logo / favicon | `website/assets/logo.svg` |
| QQ 交流群二维码 | `website/assets/qq-group.png` |
| 部署配置 | `.github/workflows/pages.yml` |
| 新版品牌站（薄荷主题 + Terminal Pane 终端窗格，tdsf.hengwork.cn 部署源） | `site/`（见 `site/README.md`） |
| 设计方向与历史记录 | `docs/updates/`、README 的「宣传页维护」小节 |

快速查某个资源被谁引用：

```bash
rg -n "assets/" website/index.html website/en/index.html website/style.css website/script.js
```

## 2. 目录结构

```
website/
├── index.html                中文首页（默认 /）
├── en/
│   └── index.html            英文首页（/en/，相对路径用 ../）
├── style.css                 两页共用样式（灰度设计系统 + 平台卡薄荷强调）
├── script.js                 两页共用脚本
├── README.md                 本索引
└── assets/
    ├── logo.svg              品牌 logo / favicon
    ├── product-hero.png      首屏产品截图（LCP 图，也用作 og:image）
    ├── qq-group.png          QQ 交流群二维码
    └── video/
        ├── demo.mp4          演示视频（网页压缩版，faststart）
        ├── poster.png        演示视频封面
        └── .gitkeep
```

被 `.gitignore` 排除、**不入库**的本地文件（不要当线上版本）：

- `website/assets/video/宣传视频.mp4` —— 未压缩原件（>100MB，超 GitHub 单文件上限）
- `website/assets/video/README.md` —— 内部拍摄/摆放说明，不属于公开产品文档

## 3. 图片与视频素材索引

| 文件 | 用途 | 规格 / 大小 | 代码引用位置 | 更新方式 |
|---|---|---|---|---|
| `assets/product-hero.png` | 首屏产品截图（LCP）、社交分享图 | 2178×1340，约 308KB | 两页首屏 `<img fetchpriority="high">`、`<link rel="preload">`、`og:image` | 同名替换同尺寸截图；两页 `alt` 同步 |
| `assets/qq-group.png` | 社区 QQ 群二维码 | 1080×1080，约 823KB | 两页 `#community` 区块（144×144）；根 `README.md` / `README.en.md` 社区段落（168×168） | 同名替换二维码图 |
| `assets/video/demo.mp4` | 演示视频（点击封面后加载） | 1280×720@30fps，H.264 High CRF25 + AAC 128k，2:54.83，约 18.1MB，`+faststart` | 两页 `#demo` 的 `<video><source>`；根 README「观看高清原片」链接指向线上此文件 | 见 §6.1 |
| `assets/video/poster.png` | 演示视频封面 | 1280×720，约 507KB | 两页 `<video poster>` 与封面按钮 `<img>` | 见 §6.1（随视频一起换） |
| `assets/logo.svg` | 品牌 logo / favicon（Terminal Pane 单窗格 + 薄荷光标） | 矢量，约 1.3KB | 两页导航、页脚、`<link rel="icon">` | 同名替换 |
| `assets/video/.gitkeep` | 保留空目录 | 0 字节 | — | 不要删 |

补充：

- 根 `README.md` 里「实机演示」的嵌入视频托管在 GitHub user-attachments，不在本目录；只有
  「观看高清原片」链接指向上面的 `website/assets/video/demo.mp4`。
- 页面里预留了首屏氛围视频槽位（`<video class="hero-bg">`，样式已在 `style.css` 的
  `.hero-media video, video.hero-bg`），素材到位前该槽位为空，不影响首屏。
- 历史视频与当前版本：当前 `demo.mp4` 为 2026-11-22 替换的新版宣传片（见 PR #62 与
  `docs/updates/`）；后续若更换，覆盖同名文件即可。

## 4. 语言自动切换

- 首次访问按浏览器语言选择：`zh-*` 进中文页（`/`），其余进英文页（`/en/`）。
- 点击页头 / 页脚的语言链接后，选择写入 `localStorage["tdsf.lang"]`，之后访问任一语言页都会按该偏好跳转。
- `?lang=zh` / `?lang=en` 可强制本次显示语言（跳转时保留参数），便于分享与验收。
- 逻辑全部在 `website/script.js` 开头；页面视觉、文案与 HTML 结构未改。

## 5. 部署机制

```text
push 到 main 且改动 website/**
  → .github/workflows/pages.yml
  → actions/upload-pages-artifact  (path: website，整目录原样上传)
  → actions/deploy-pages
  → https://harryopo.github.io/tdsf-terminal-agent/   约 1–3 分钟生效（CDN 缓存）
```

- 仓库 **Settings → Pages → Source** 必须是 **GitHub Actions**。
- 只有 `website/` 下的改动触发部署；改 `src/`、`src-tauri/` 不影响宣传页。
- 需要手动重发时：`gh workflow run pages.yml --repo harryopo/tdsf-terminal-agent --ref main`。
  若同一个 run 重跑后出现 `Multiple artifacts named "github-pages"`，用 `workflow_dispatch` 触发全新 run 即可。
- 线上缓存：浏览器若仍显示旧版，按 `Ctrl+F5`（CDN 通常几分钟内过期）。

## 6. 更新操作

### 6.1 更换演示视频与封面

1. 压缩为新片（要求 H.264 + AAC、`+faststart`，否则浏览器要下完整个文件才出画）：

   ```bash
   ffmpeg -i "源视频.mp4" -vf "scale=1280:720,setsar=1,fps=30" \
     -c:v libx264 -crf 25 -preset medium -profile:v high -pix_fmt yuv420p \
     -c:a aac -b:a 128k -movflags +faststart website/assets/video/demo.mp4
   ```

2. 检查 `moov` 已在文件头（offset 很小）：

   ```bash
   python -c "d=open('website/assets/video/demo.mp4','rb').read(1048576); print(d.find(b'moov'))"
   ```

3. 生成封面（16:9 裁切或整窗截图构图，1280×720），覆盖 `website/assets/video/poster.png`。
4. 两页 `index.html` / `en/index.html` 中封面 `<img>` 的 `width` / `height` 与 `alt` 同步更新。
5. 本地验证：起静态服务点开封面能播放（`readyState=4`、`duration` 正确、可拖动进度条）。

### 6.2 更换首屏产品截图

- 覆盖 `website/assets/product-hero.png`（保持约 2178×1340、宽高比与页面 `width/height` 属性一致）。
- 两页首屏 `<img>` 的 `alt` 同步；`og:image` 指向同一路径，无需改。
- 这是 LCP 图：保持 `rel="preload"` 与 `fetchpriority="high"`，不要改成 lazy。

### 6.3 修改文案 / 页面结构

- 中英两页**结构同构**，改一处要同步改另一处，避免内容漂移。
- 改完检查站内链接与锚点（导航、页内 `#id`、相对路径）。
- 样式变量（颜色、字号、间距）集中在 `style.css` 的 `:root`；页面保持灰度，唯一色相是平台卡的薄荷强调 `#5FE3C0`（`--mint`）。

### 6.4 本地预览

- 直接打开 `website/index.html`（相对路径可用）；或 `npx serve website` 后访问 `/` 与 `/en/`。
- 视频走相对路径，本地静态服务下同样能点开播放。

## 7. 变更记录与约定

- 2026-11-05：宣传页维护说明写入 README（中英，提交 `9ff9d89`）。
- 2026-11-22：演示视频换为《TDSF宣传视频2》压缩版 + 新封面（PR #62，18.1MB，`+faststart`）。
- 2026-12-17：官网加入 RC3 下载、QQ 交流群与商务合作入口（`assets/qq-group.png`）。
- 2026-12-29：Logo 换为 Terminal Pane 单窗格（米白/灰/薄荷）；`#start` 区块同步三张平台卡（Windows 安装包 / macOS·Linux 从源码运行），标题改为「下载与运行 / Download and run」。
- 更多历史改动见 `git log -- website/`。
- 提交规范：`feat(site): …` / `docs(site): …`；一次只改网站相关文件，不混入源码改动。
