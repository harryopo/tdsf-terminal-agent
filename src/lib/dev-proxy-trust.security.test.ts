// @vitest-environment node
import { readFileSync } from "node:fs";
import { expect, it } from "vitest";

it("does not install the retired development proxy parser", () => {
  const lockfile = readFileSync(new URL("../../pnpm-lock.yaml", import.meta.url), "utf8");

  expect(lockfile).not.toMatch(/^ {2}proxy-addr@/m);
});
