# 2026-11-29 开发依赖安全更新

Dependabot #152 覆盖 `minimatch` 7.0.0 至 11.0.1 之前的版本。主线锁文件中命中的是 TypeScript ESLint、shadcn 和 ESLint 缓存链上的开发依赖。 [上游告警](https://github.com/advisories/GHSA-g3hv-75wg-m249)

- 在现有包版本范围内将 TypeScript ESLint 解析至 8.74.0、shadcn 至 4.23.1，两条链均解析到 `minimatch 11.0.9`。
- 将 `flat-cache` 解析至 4.0.1，移除旧 `rimraf` 与 `glob` 引入的 `minimatch 9.0.9`。
- 对比锁文件确认 421 个生产依赖快照和已有覆盖规则一致。保留现有 ESLint 9、TypeScript 和项目 Node.js 要求。

Windows 冻结安装、Lint、类型检查、2,238 项 Vitest 测试与前端构建均通过。应用引用的 shadcn 样式内容与主线基线一致。
