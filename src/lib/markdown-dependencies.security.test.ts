// @vitest-environment node
import { createRequire } from "node:module";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Streamdown } from "streamdown";
import { describe, expect, it } from "vitest";

// Use the actual renderer shared by Markdown preview, Skill reference and Agent chat.
function renderMarkdown(markdown: string, mode: "static" | "streaming" = "static") {
  return renderToStaticMarkup(
    createElement(Streamdown, { mode, parseIncompleteMarkdown: mode === "streaming" }, markdown),
  );
}

describe("Streamdown HTML parser", () => {
  it.each(["static", "streaming"] as const)(
    "keeps rendering after malformed Unicode in %s mode",
    (mode) => {
      const malformed = String.fromCharCode(0xdc00, 0xdc00);
      const result = renderMarkdown("<div>" + malformed + " after</div>", mode);
      expect(result).toContain(" after</div>");
    },
  );

  it("handles adjacent different low surrogates without crashing", () => {
    const malformed = String.fromCharCode(0xdc00, 0xdc01, 0xdc02);
    expect(renderMarkdown("<div>" + malformed + " after</div>")).toContain(" after</div>");
  });

  it("preserves regular raw markup, valid Unicode and HTML entities", () => {
    const result = renderMarkdown("<div><em>中文😀</em>&amp;<b>ok</b></div>");
    expect(result).toContain("<em>中文😀</em>");
    expect(result).toContain("&amp;<b>ok</b>");
  });

  it("preserves table markup and sanitization", () => {
    const result = renderMarkdown(
      '<table><tr><td>ok</td></tr></table>\n\n<div><script>ignored</script><img src="https://example.invalid/image" onerror="ignored"></div>',
    );
    expect(result).toContain("<td");
    expect(result).toContain("ok");
    expect(result).not.toMatch(/<script\b/i);
    expect(result).not.toMatch(/onerror\s*=/i);
  });
});

const require = createRequire(import.meta.url);
const toolkit = createRequire(require.resolve("mermaid"))("es-toolkit/compat");

describe("Mermaid's resolved es-toolkit", () => {
  it("rejects a multiple-parameter template variable", () => {
    expect(() => toolkit.template("example", { variable: "data,extra" })).toThrow(/Invalid `variable`/);
  });

  it("preserves normal template interpolation", () => {
    const compile = toolkit.template("<%= data.value %>", { variable: "data" });
    expect(compile({ value: "ok" })).toBe("ok");
  });
});
