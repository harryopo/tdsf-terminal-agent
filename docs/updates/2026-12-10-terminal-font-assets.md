# 2026-12-10 终端字体同源加载

中文路径下的开发环境曾出现字体请求失败，终端回退到比例字体。主窗口和设置页现通过共用样式从应用自身的 `/fonts/` 加载 Inter Variable 和 JetBrains Mono。资源来源为锁定的 Fontsource 5.3.0，保留原有 WOFF2 子集与两份 SIL OFL 1.1 许可。

字体资源回归校验比对锁定包、应用资产和许可证。日后更新 Fontsource 时，同步替换对应 WOFF2、字重与 Unicode 范围，再运行 `pnpm exec vitest run src/lib/fontsAssets.test.ts` 和 `pnpm build`。
