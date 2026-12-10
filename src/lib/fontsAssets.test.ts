// @vitest-environment node
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";

const sources = [
  {
    pkg: "@fontsource-variable/inter",
    styles: ["index.css"],
    notice: "Inter-OFL.txt",
  },
  {
    pkg: "@fontsource/jetbrains-mono",
    styles: ["400.css", "500.css", "700.css"],
    notice: "JetBrainsMono-OFL.txt",
  },
];

it("serves the pinned font subsets and their licenses from the app origin", () => {
  const stylesheet = readFileSync("src/styles/fonts.css", "utf8");
  const served = new Set(
    [...stylesheet.matchAll(/url\(\/fonts\/([\w-]+\.woff2)\)/g)].map((match) => match[1]),
  );
  const expected = new Set<string>();
  for (const { pkg, styles, notice } of sources) {
    const installed = join("node_modules", pkg);
    expect(readFileSync(join("public/fonts", notice), "utf8")).toBe(
      readFileSync(join(installed, "LICENSE"), "utf8"),
    );
    for (const path of styles) {
      const css = readFileSync(join(installed, path), "utf8");
      for (const [, name] of css.matchAll(/url\(\.\/files\/([\w-]+\.woff2)\)/g)) {
        expected.add(name);
        expect(readFileSync(join("public/fonts", name))).toEqual(
          readFileSync(join(installed, "files", name)),
        );
      }
    }
  }
  expect(served).toEqual(expected);
  expect(served.size).toBeGreaterThan(0);
  expect(readFileSync("src/main.tsx", "utf8")).not.toMatch(/import ["']@fontsource/);
});
