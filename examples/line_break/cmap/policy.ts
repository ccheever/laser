import { covers_ascii, glyph } from "./cmap.lsrk";

// Choose the glyph for a one-letter label such as "A:" only when
// the font covers the whole label with its first supported table.
export function choose(data: Uint8Array, cp: number): number {
  if (cp < 33 || cp > 126) return 0;
  const label = new Uint8Array([cp, 58]);
  return covers_ascii(data, label) ? glyph(data, cp) : 0;
}
