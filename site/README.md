# TDSF 品牌官网（tdsf.hengwork.cn）

面向自有服务器部署的静态品牌首页：**Cursor Mint 主题** + **Stacked Panes「一体化窗格」标识**，
按用户系统语言自动选择英文 / 中文。

## 目录

```
site/
├── index.html        单页首页（英文 / 中文双语文案，CSS 切换）
├── styles.css        品牌设计系统（墨黑 #081018 / 薄荷 #5FE3C0 / 暖纸 #F3EEE1）
├── app.js            语言切换、meta/alt 更新、演示视频点击播放
├── assets/
│   └── logo.svg      Stacked Panes 标识（薄荷光标块）
└── README.md         本文件
```

产品截图、演示视频、二维码等大文件不重复入库：导出时从 `website/assets/` 复制。

## 本地预览与导出

```bash
node scripts/export-hengwork-site.mjs
npx serve dist/tdsf-hengwork-site
# 或（Windows）
Compress-Archive -Path dist/tdsf-hengwork-site/* -DestinationPath dist/tdsf-hengwork-site.zip -Force
```

把 `dist/tdsf-hengwork-site/` 里的全部文件（或解压后的 zip 内容）放到
`https://tdsf.hengwork.cn/` 的站点根目录即可，纯静态、无构建、无外部请求。
所有资源为相对路径（`assets/...`），放在任意子路径也能工作。

## 语言行为

- 首次打开：读 `navigator.languages[0]` / `navigator.language`，以 `zh` 开头显示中文，其余显示英文。
- 右上角 `EN / 中文` 按钮可手动切换，选择写入 `localStorage["tdsf.site.lang"]`，下次访问沿用。
- `?lang=zh` / `?lang=en` 可强制语言（不写入本地偏好），便于截图和验收。
- 页面不跳转、不依赖服务器语言协商；无 JS 时默认显示英文。

## 内容与链接口径

- 平台：Windows 10 & 11 有安装包；macOS / Linux 仅提供 From source（从源码运行），与 README 一致。
- 链接指向公开 GitHub 仓库 / Releases / README / LICENSE；未放 "Tests passing" 徽章。
- 公开文案口径：在开源终端项目的架构基础之上开发完善；不出现上游项目名。

## 来源

- 品牌设计稿与选型记录：`docs/design/2026-12-29-brand/`（本机，未入库）。
- 页面素材：`website/assets/product-hero.png`、`website/assets/video/{demo.mp4,poster.png}`、`website/assets/qq-group.png`。
