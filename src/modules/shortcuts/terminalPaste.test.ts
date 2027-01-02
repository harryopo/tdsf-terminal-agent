import { expect, it } from "vitest";
import { IS_MAC } from "@/lib/platform";
import { SHORTCUTS } from "./shortcuts";

it("reserves Ctrl+Shift+V for terminal paste without removing the macOS binding", () => {
  expect(SHORTCUTS.find((s) => s.id === "pane.splitSshDown")?.defaultBindings)
    .toEqual(IS_MAC ? [{ meta: true, shift: true, key: "v" }] : []);
});
