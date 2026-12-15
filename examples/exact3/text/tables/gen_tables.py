#!/usr/bin/env python3
"""Generate K source directly from Unicode files, outside the library build.

Adapted from Exact3 text/tables/gen_tables.py at fa6a2bcc. Keep its
property decoding, trie search and tie-breaking. Emit little-endian K ROM.
"""

from __future__ import annotations
import argparse
from dataclasses import dataclass
from pathlib import Path

UNICODE_VERSION = "18.0.0"
CODE_POINTS = 0x110000
BYTE_BUDGET = 60_000

# DerivedLineBreak.txt and DerivedEastAsianWidth.txt give these narrower
# defaults as directives. The input files describe them in their headers.
IDEOGRAPH_RANGES = ("3400..4DBF", "4E00..9FFF", "F900..FAFF", "20000..2FFFD", "30000..3FFFD")
LINE_BREAK_DEFAULTS = (
    *((r, "ID") for r in IDEOGRAPH_RANGES),
    ("1F000..1F7FF", "ID"),
    ("1F900..1FAFF", "ID"),
    ("1FC00..1FFFD", "ID"),
    ("20A0..20CF", "PR"),
)
WIDTH_DEFAULTS = tuple((r, "W") for r in IDEOGRAPH_RANGES)


def read(ucd, name):
    path = ucd / f"{name}.txt"
    lines = path.read_text(encoding="utf-8").splitlines()
    header = (
        f"# Version: {UNICODE_VERSION}"
        if name == "emoji-data" else f"# {name}-{UNICODE_VERSION}.txt"
    )
    if header not in lines[:12]:
        raise ValueError(f"{path} must be Unicode {UNICODE_VERSION}")
    return lines


def records(lines, *, missing=False):
    for line in lines:
        if missing:
            if not line.startswith("# @missing:"):
                continue
            line = line.removeprefix("# @missing:")
        if data := line.partition("#")[0].strip():
            yield tuple(field.strip() for field in data.split(";"))


def bounds(span):
    start, _, end = span.partition("..")
    lo, hi = int(start, 16), int(end or start, 16)
    if not 0 <= lo <= hi < CODE_POINTS:
        raise ValueError(f"invalid code point range {span}")
    return lo, hi + 1


def paint(values, span, value):
    start, stop = bounds(span)
    values[start:stop] = bytes([value]) * (stop - start)


def property_values(lines, default, decode, extra_defaults=()):
    values = bytearray([default]) * CODE_POINTS
    defaults = list(records(lines, missing=True))
    full_range = (0, CODE_POINTS)
    layers = (
        (row for row in defaults if bounds(row[0]) == full_range),
        extra_defaults,
        (row for row in defaults if bounds(row[0]) != full_range),
        records(lines),
    )
    for layer in layers:
        for span, *fields in layer:
            value = decode(fields)
            if value is not None:
                paint(values, span, value)
    return values


@dataclass
class PropertyEnum:
    variants: list[str]
    aliases: dict[str, int]

    @classmethod
    def from_rows(cls, rows, property_name, *, long_names=False, last=()):
        names = [row[1:] for row in rows if row[0] == property_name]
        # Put unused legacy values after the values stored in the trie.
        names.sort(key=lambda row: row[0] in last)
        variants = [row[int(long_names)].replace("_", "") for row in names]
        if not variants or len(set(variants)) != len(variants) or len(variants) > 256:
            raise ValueError(f"invalid enum for {property_name}")
        aliases = {alias: index for index, row in enumerate(names) for alias in row}
        return cls(variants, aliases)

    def decode(self, fields):
        value, = fields
        return self.aliases[value]


def intern_blocks(values, shift):
    size = 1 << shift
    blocks = {}
    index = []
    for start in range(0, len(values), size):
        block = values[start:start + size]
        index.append(blocks.setdefault(block, len(blocks)))
    return index, list(blocks)


def index_bits(count):
    return max(1, (count - 1).bit_length())


def packed_size(count, bits):
    return (count * bits + 7) // 8


def pack(values, bits):
    """Write fixed-width values, least significant bit first."""
    data = bytearray()
    word = used = 0
    for value in values:
        word |= value << used
        used += bits
        while used >= 8:
            data.append(word & 0xFF)
            word >>= 8
            used -= 8
    if used:
        data.append(word)
    return data


@dataclass
class LeafRuns:
    changes: list[int]
    values: list[int]

    @classmethod
    def encode(cls, leaves):
        changes = []
        values = []
        for leaf in leaves:
            start = len(values)
            mask = 0
            values.append(leaf[0])
            for bit, (left, right) in enumerate(zip(leaf, leaf[1:])):
                if left != right:
                    mask |= 1 << bit
                    values.append(right)
            if start > 0xFFFF:
                raise ValueError("leaf run offsets exceed u16")
            changes.append((start << 16) | mask)
        return cls(changes, values)

    def bytes(self, bits):
        return 4 * len(self.changes) + packed_size(len(self.values), bits)


@dataclass
class PackedTrie:
    bits: int
    leaf_shift: int
    page_shift: int
    top: list[int]
    middle: list[bytes | tuple[int, ...]]
    leaves: list[bytes]
    runs: LeafRuns | None

    @property
    def top_bits(self):
        return index_bits(len(self.middle))

    @property
    def middle_bits(self):
        return index_bits(len(self.leaves))

    @property
    def bytes(self):
        top = packed_size(len(self.top), self.top_bits)
        middle = packed_size(len(self.middle) << self.page_shift, self.middle_bits)
        leaves = (len(self.leaves) << self.leaf_shift) * self.bits // 8
        if self.runs is not None:
            leaves = self.runs.bytes(self.bits)
        return top + middle + leaves

    @classmethod
    def compress(cls, values):
        values = bytes(values)
        bits = max(1, max(values).bit_length())
        best = None
        for leaf_shift in range(3, 9):
            index, leaves = intern_blocks(values, leaf_shift)
            index = bytes(index) if len(leaves) <= 256 else tuple(index)
            runs = None
            if leaf_shift <= 4:
                candidate_runs = LeafRuns.encode(leaves)
                dense_size = packed_size(len(leaves) << leaf_shift, bits)
                if candidate_runs.bytes(bits) < dense_size:
                    runs = candidate_runs
            for page_shift in range(3, 9):
                top, middle = intern_blocks(index, page_shift)
                candidate = cls(bits, leaf_shift, page_shift, top, middle, leaves, runs)
                if best is None or candidate.bytes < best.bytes:
                    best = candidate
        return best


PREFIX = {"EastAsianWidth": "EA", "LineBreakClass": "LB", "BidiClass": "BC",
          "GraphemeBreakClass": "GCB", "IndicConjunctBreak": "INCB", "Script": "SC"}
HEADER = f"// Generated Unicode {UNICODE_VERSION} tables. See README.md for provenance.\n"


def literal(name, data):
    escaped = "".join(f"\\x{x:02x}" for x in data)
    return f'const TT_{name}: Slice[u8]=b"{escaped}"\n'


def accessor(name, size, page, top, middle, bits, runs):
    index = (f"tt_run(cp:, leaf:, size: {size}, changes: TT_{name}_CHANGES)" if runs
             else f"(leaf<<{size})|(cp&{(1 << size) - 1})")
    return (
        f"fn tt_raw_{name.lower()}(cp: u32) -> u32:\n"
        "\tfacets no_gc\n"
        f"\tlet leaf=tt_leaf(cp:, size: {size}, page: {page}, top_bits: {top}, "
        f"middle_bits: {middle}, top: TT_{name}_TOP, middle: TT_{name}_MIDDLE)\n"
        f"\tlet index={index}\n"
        f"\treturn tt_packed(data: TT_{name}_LEAVES, bits: {bits}, index:)\n"
    )


class KModule:
    def __init__(self):
        self.sections = [HEADER]
        self.names = []
        self.byte_sizes = {}
        self.accessors = []

    def enum(self, name, values, enum):
        prefix = PREFIX[name]
        self.names.append(literal(prefix + "_NAMES", ("\0".join(enum.variants) + "\0").encode()))
        for i, variant in enumerate(enum.variants):
            self.sections.append(f"const TT_{prefix}_{variant}: u32={i}\n")
        self.array(values, "u8", range(len(enum.variants)))

    def array(self, name, ty, values):
        size = {"u8": 1, "u32": 4, "i32": 4, "u16": 2}[ty]
        raw = b"".join(v.to_bytes(size, "little", signed=ty == "i32") for v in values)
        self.sections.append(literal(name, raw))
        self.byte_sizes[name] = len(raw)

    def trie(self, name, values):
        trie = PackedTrie.compress(values)
        self.array(name + "_TOP", "u8", pack(trie.top, trie.top_bits))
        middle = (v for block in trie.middle for v in block)
        self.array(name + "_MIDDLE", "u8", pack(middle, trie.middle_bits))
        if trie.runs is None:
            leaves = (v for block in trie.leaves for v in block)
        else:
            self.array(name + "_CHANGES", "u32", trie.runs.changes)
            leaves = trie.runs.values
        self.array(name + "_LEAVES", "u8", pack(leaves, trie.bits))
        self.accessors.append(accessor(name, trie.leaf_shift, trie.page_shift, trie.top_bits,
                                       trie.middle_bits, trie.bits, trie.runs is not None))

    def render(self, module):
        total = "+".join(f"as_u64(TT_{name}.len)" for name in self.byte_sizes)
        return ("".join(self.sections) + "".join(self.accessors)
                + f"fn tt_{module}_bytes() -> u64:\n\tfacets no_gc\n\treturn {total}\n")


def line_break_module(ucd, aliases):
    module = KModule()
    line_break = PropertyEnum.from_rows(aliases, "lb")
    width = PropertyEnum.from_rows(aliases, "ea")
    module.sections.append(literal("UNICODE_VERSION", UNICODE_VERSION.encode()))
    module.enum("LineBreakClass", "LINE_BREAK_VALUES", line_break)
    module.enum("EastAsianWidth", "WIDTH_VALUES", width)
    module.trie("LINE_BREAK", property_values(
        read(ucd, "LineBreak"), line_break.aliases["XX"], line_break.decode, LINE_BREAK_DEFAULTS,
    ))
    module.trie("WIDTH", property_values(
        read(ucd, "EastAsianWidth"), width.aliases["N"], width.decode, WIDTH_DEFAULTS,
    ))
    return module


def single_code_point(span):
    start, stop = bounds(span)
    if stop != start + 1:
        raise ValueError(f"expected a single code point, got {span}")
    return start


def bidi_module(ucd, aliases):
    module = KModule()
    bidi = PropertyEnum.from_rows(aliases, "bc")
    module.enum("BidiClass", "BIDI_VALUES", bidi)
    module.trie("BIDI", property_values(read(ucd, "DerivedBidiClass"), bidi.aliases["L"], bidi.decode))

    mirrors = {
        single_code_point(cp): single_code_point(target)
        for cp, target in records(read(ucd, "BidiMirroring"))
    }
    bracket_types = {}
    for cp, partner, kind in records(read(ucd, "BidiBrackets")):
        cp = single_code_point(cp)
        if mirrors.get(cp) != single_code_point(partner):
            raise ValueError(f"U+{cp:04X} bracket pair differs from its mirroring glyph")
        bracket_types[cp] = {"o": 1, "c": 2}[kind]

    # A bracket's partner is its mirroring glyph. Share a palette of signed
    # deltas, with two low bits for the optional bracket type.
    values = bytearray(CODE_POINTS)
    palette = {}
    for cp, target in sorted(mirrors.items()):
        if target == 0 or 0xD800 <= target <= 0xDFFF:
            raise ValueError(f"U+{target:04X} is not a representable mirror target")
        entry = ((target - cp) << 2) | bracket_types.get(cp, 0)
        values[cp] = palette.setdefault(entry, len(palette) + 1)
    module.trie("BIDI_GLYPH", values)
    module.array("GLYPH_DELTAS", "i32", palette)
    return module


def grapheme_module(ucd, aliases):
    module = KModule()
    grapheme = PropertyEnum.from_rows(
        aliases, "GCB", long_names=True, last=("EB", "EBG", "EM", "GAZ"),
    )
    incb = PropertyEnum.from_rows(aliases, "InCB", long_names=True)
    module.enum("GraphemeBreakClass", "GRAPHEME_VALUES", grapheme)
    module.enum("IndicConjunctBreak", "INCB_VALUES", incb)

    def decode_incb(fields):
        if fields[0] == "InCB":
            return incb.decode(fields[1:])
        return None

    def decode_pictographic(fields):
        if fields[0] == "Extended_Pictographic":
            return 1
        return None

    grapheme_values = property_values(
        read(ucd, "GraphemeBreakProperty"), grapheme.aliases["Other"], grapheme.decode,
    )
    incb_values = property_values(
        read(ucd, "DerivedCoreProperties"), incb.aliases["None"], decode_incb,
    )
    pictographic = property_values(read(ucd, "emoji-data"), 0, decode_pictographic)
    module.trie("PICTOGRAPHIC", pictographic)

    def decode_category(fields):
        category, = fields
        return {"Cn": 1, "Pi": 2, "Pf": 2, "Mn": 3, "Mc": 3}.get(category, 0)

    categories = property_values(read(ucd, "DerivedGeneralCategory"), 1, decode_category)
    # Four grapheme bits, two conjunct bits, and two category bits.
    if max(grapheme_values) >= 16 or max(incb_values) >= 4:
        raise ValueError("grapheme or conjunct property exceeds its bit width")
    module.trie("GRAPHEME", bytes(
        gcb | (icb << 4) | (category << 6)
        for gcb, icb, category in zip(grapheme_values, incb_values, categories)
    ))
    return module


def script_module(ucd, aliases):
    module = KModule()
    script = PropertyEnum.from_rows(aliases, "sc", long_names=True)
    module.enum("Script", "SCRIPT_VALUES", script)
    module.trie("SCRIPT", property_values(
        read(ucd, "Scripts"), script.aliases["Unknown"], script.decode,
    ))

    lists = {}
    values = bytearray(CODE_POINTS)
    for span, names in records(read(ucd, "ScriptExtensions")):
        scripts = tuple(script.aliases[name] for name in names.split())
        paint(values, span, lists.setdefault(scripts, len(lists) + 1))
    module.trie("SCRIPT_EXTENSIONS", values)

    offsets = [0]
    flat = []
    for scripts in lists:
        flat.extend(scripts)
        offsets.append(len(flat))
    if offsets[-1] > 0xFFFF:
        raise ValueError("script extension list offsets exceed u16")
    module.array("SCRIPT_EXT_OFFSETS", "u16", offsets)
    module.array("SCRIPT_EXT_SCRIPTS", "u8", flat)
    return module


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ucd", type=Path, help="directory containing the Unicode data files")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    ucd = args.ucd
    aliases = list(records(read(ucd, "PropertyValueAliases")))
    modules = {
        "lb": line_break_module(ucd, aliases),
        "bidi": bidi_module(ucd, aliases),
        "grapheme": grapheme_module(ucd, aliases),
        "script": script_module(ucd, aliases),
    }

    total = sum(sum(module.byte_sizes.values()) for module in modules.values())
    if total > BYTE_BUDGET:
        raise ValueError(f"{total:,} table bytes exceed the {BYTE_BUDGET:,}-byte budget")

    args.output.mkdir(parents=True, exist_ok=True)
    for name, module in modules.items():
        (args.output / f"gen_{name}.lsrk").write_text(module.render(name), encoding="utf-8")
    names = "".join(part for module in modules.values() for part in module.names)
    (args.output / "gen_names.lsrk").write_text(HEADER + names, encoding="utf-8")
    print(f"Total: {total:,} bytes")


if __name__ == "__main__":
    main()
