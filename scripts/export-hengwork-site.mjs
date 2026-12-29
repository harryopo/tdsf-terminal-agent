#!/usr/bin/env node
/**
 * Assemble the self-contained static site for https://tdsf.hengwork.cn/
 * into dist/tdsf-hengwork-site/.
 *
 * Source pages/JS/CSS/logo live in site/ (tracked).
 * Large media is reused from website/assets/ so the repo keeps a single copy.
 *
 * Usage: node scripts/export-hengwork-site.mjs
 * Zip (PowerShell):
 *   Compress-Archive -Path dist/tdsf-hengwork-site/* -DestinationPath dist/tdsf-hengwork-site.zip -Force
 */
import { copyFile, mkdir, rm, stat } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const out = path.join(root, "dist", "tdsf-hengwork-site");

const copies = [
  ["site/index.html", "index.html"],
  ["site/styles.css", "styles.css"],
  ["site/app.js", "app.js"],
  ["site/assets/logo.svg", "assets/logo.svg"],
  ["website/assets/product-hero.png", "assets/product-hero.png"],
  ["website/assets/qq-group.png", "assets/qq-group.png"],
  ["website/assets/video/poster.png", "assets/video/poster.png"],
  ["website/assets/video/demo.mp4", "assets/video/demo.mp4"],
];

await rm(out, { recursive: true, force: true });
await mkdir(path.join(out, "assets", "video"), { recursive: true });

let total = 0;
for (const [from, to] of copies) {
  const src = path.join(root, from);
  const dest = path.join(out, to);
  await copyFile(src, dest);
  const size = (await stat(dest)).size;
  total += size;
  console.log(`${to.padEnd(32)} ${String(size).padStart(10)} B`);
}

console.log(`\nExported ${copies.length} files, ${(total / 1024 / 1024).toFixed(2)} MB -> ${path.relative(root, out)}`);
console.log("Zip: Compress-Archive -Path dist/tdsf-hengwork-site/* -DestinationPath dist/tdsf-hengwork-site.zip -Force");
