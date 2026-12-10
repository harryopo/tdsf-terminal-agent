/** Normalize an address for the embedded preview and its external-open action. */
export function normalizePreviewUrl(raw: string, appOrigin: string): string | null {
  let address = raw.trim();
  if (
    /^localhost(?::|\/|$)/i.test(address) ||
    /^\d{1,3}(?:\.\d{1,3}){3}(?::|\/|$)/.test(address) ||
    /^\[[0-9a-f:]+\](?::|\/|$)/i.test(address)
  ) {
    address = `http://${address}`;
  } else if (/^[\w.-]+\.[a-z]{2,}(?::|\/|$)/i.test(address)) {
    address = `https://${address}`;
  }
  if (!/^https?:\/\//i.test(address)) return null;

  try {
    const url = new URL(address);
    if (
      url.origin === appOrigin ||
      url.hostname.replace(/\.$/, "") === "tauri.localhost" ||
      url.username ||
      url.password
    ) return null;
    return url.href;
  } catch {
    return null;
  }
}
