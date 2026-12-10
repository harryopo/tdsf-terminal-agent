import { fireEvent, render, screen } from "@testing-library/react";
import { createElement } from "react";
import { describe, expect, it, vi } from "vitest";

import { PreviewAddressBar } from "./PreviewAddressBar";
import { PreviewPane } from "./PreviewPane";
import { normalizePreviewUrl } from "./previewUrl";

describe("embedded preview addresses", () => {
  it("normalizes loopback and website addresses", () => {
    const origin = "http://tauri.localhost";
    expect(normalizePreviewUrl("localhost:8123", origin)).toBe("http://localhost:8123/");
    expect(normalizePreviewUrl("[::1]:8123", origin)).toBe("http://[::1]:8123/");
    expect(normalizePreviewUrl("example.invalid/docs", origin)).toBe("https://example.invalid/docs");
  });

  it("rejects unsupported addresses and the app origin", () => {
    const origin = "http://localhost:5173";
    for (const address of [
      "mailto:hello@example.invalid",
      "data:text/plain,example",
      "http://localhost:5173/preview",
      "https://tauri.localhost./",
      "https://fixture@example.invalid/",
    ]) {
      expect(normalizePreviewUrl(address, origin)).toBeNull();
    }
  });

  it("renders a supported URL with restricted iframe permissions", () => {
    render(createElement(PreviewPane, {
      url: "https://example.invalid/",
      visible: true,
      onUrlChange: vi.fn(),
    }));
    const iframe = screen.getByTitle("Preview");
    expect(iframe.getAttribute("src")).toBe("https://example.invalid/");
    expect(iframe.getAttribute("sandbox")).toBe("allow-scripts allow-forms");
    expect(iframe.getAttribute("allow")).toBe("fullscreen");
    expect(iframe.getAttribute("referrerpolicy")).toBe("no-referrer");
  });

  it("does not render or open a stored unsupported address", () => {
    render(createElement(PreviewPane, {
      url: "mailto:hello@example.invalid",
      visible: true,
      onUrlChange: vi.fn(),
    }));
    expect(screen.queryByTitle("Preview")).toBeNull();
    expect(screen.getByTitle("Open in system browser")).toHaveProperty("disabled", true);
    expect(screen.getByRole("status")).toBeTruthy();
  });

  it("validates the address bar before navigation", () => {
    const onSubmit = vi.fn();
    render(createElement(PreviewAddressBar, { url: "", onSubmit, onReload: vi.fn() }));
    const input = screen.getByPlaceholderText("http://localhost:3000");
    fireEvent.change(input, { target: { value: "mailto:hello@example.invalid" } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(onSubmit).not.toHaveBeenCalled();
    fireEvent.change(input, { target: { value: "localhost:8123" } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(onSubmit).toHaveBeenCalledWith("http://localhost:8123/");
  });
});
