"""Change K only in scratch. Require a test failure, never a build failure."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess

scratch = Path(os.environ["TMPDIR"])
source = (scratch / "fixtures.lsrk").read_text()
cases = [
    ("private_cp", "fn tt_bidi_mapping(cp: u32) -> u32:\n\tfacets no_gc\n\tif not tt_is_scalar(cp): return TT_INVALID", "fn tt_bidi_mapping(cp: u32) -> u32:\n\tfacets no_gc\n\tif not tt_is_scalar(cp): return 0"),
    ("private_tag", "tag>=TT_SCRIPT_EXT_OFFSETS.len/2: return TT_INVALID", "tag>=TT_SCRIPT_EXT_OFFSETS.len/2: return 0"),
    ("budget", "bytes<=60000", "bytes<=60001"),
    ("utf8", "lead<194", "lead<193"),
    ("packed", "shift=bit&7", "shift=bit&3"),
    ("range", "limit=hi+1", "limit=hi"),
    ("alias", "same: return dict[i+2]", "same: return 0"),
    ("seed", "prop==13: return 66", "prop==13: return 0"),
    ("header", 'text: b"18.0.0"', 'text: b"17.0.0"'),
    ("scalar", "cp<0xd800", "cp<=0xd800"),
    ("script", "TT_SCRIPT_VALUES[tag]", "TT_SCRIPT_VALUES[0]"),
    ("ext_len", "tag==0: return 1", "tag==0: return 2"),
    ("ext_order", "TT_SCRIPT_EXT_SCRIPTS[start+i]", "TT_SCRIPT_EXT_SCRIPTS[start]"),
    ("ext_implicit", "i==0: return tt_script(cp)", "i==0: return TT_SC_Common"),
    ("ext_end", "i>=tt_extension_offset", "i>tt_extension_offset"),
    ("bytes", "+tt_script_bytes()", "+tt_lb_bytes()"),
    ("grapheme", "tt_grapheme(cp)&15", "tt_grapheme(cp)&7"),
    ("indic", "tt_grapheme(cp)>>4", "tt_grapheme(cp)>>5"),
    ("unassigned", "tt_grapheme(cp)>>6)==1", "tt_grapheme(cp)>>6)==2"),
    ("punctuation", "tt_grapheme(cp)>>6)==2", "tt_grapheme(cp)>>6)==3"),
    ("mark", "tt_grapheme(cp)>>6)==3", "tt_grapheme(cp)>>6)==1"),
    ("pict", "tt_raw_pictographic(cp)!=0", "tt_raw_pictographic(cp)==0"),
    ("bidi", "TT_BIDI_VALUES[tag]", "TT_BIDI_VALUES[0]"),
    ("bracket", "kind==TT_BRACKET_Close", "kind==0"),
    ("mirror", "tt_checked_pair(tt_bidi_mapping(cp))>>2", "tt_checked_pair(tt_bidi_mapping(cp))>>3"),
    ("delta", "(cp<<2)+%entry", "(cp<<2)-%entry"),
    ("line", "TT_LINE_BREAK_VALUES[tag]", "TT_LINE_BREAK_VALUES[0]"),
    ("run", "runs>>16", "runs>>17"),
    ("version", "TT_UNICODE_VERSION[i]", "TT_UNICODE_VERSION[0]"),
    ("width", "TT_WIDTH_VALUES[tag]", "TT_WIDTH_VALUES[0]"),
    ("m01", "if shift+bits>16: word=word|(as_u32(data[at+2])<<16)", ""),
    ("m02", "i>=TT_UNICODE_VERSION.len", "i==TT_UNICODE_VERSION.len"),
    ("m03", "if i==0: return tt_script(cp)", "if i!=1: return tt_script(cp)"),
    ("m04", "(cp<<2)+%entry", "(cp<<2)+entry"),
    ("m05", "(block&((1<<page)", "(block&((1<<size)"),
    ("m06", "pairs&0x3333", "pairs&0x3331"),
    ("m07", "lines>=12", "lines>=13"),
    ("m08", "if prop>=12 and lo!=hi: return false", ""),
    ("m09", "tag>=TT_SCRIPT_EXT_OFFSETS.len/2", "tag>TT_SCRIPT_EXT_OFFSETS.len/2"),
    ("m10", "cp>0xdfff)", "cp>=0xdfff)"),
    ("m11", "cp&63)", "cp&31)"),
    ("m12", "if not tt_is_scalar(cp): return false\n\treturn tt_raw_pictographic", "return tt_raw_pictographic"),
    ("m13", "kind==TT_BRACKET_Open or kind==TT_BRACKET_Close", "kind!=0"),
    ("m16", "prop==9: return 1", "prop==9: return 0"),
    ("m17", "return prop<=11 and prop!=7", "return prop==1"),
]


def run(case):
    name, old, new = case
    assert source.count(old) == 1, old
    path = scratch / f"mutant_{name}.lsrk"
    path.write_text(source.replace(old, new))
    result = subprocess.run([os.environ["LASER"], "test", path, "--target=native64", "--json"],
                            text=True, stdout=subprocess.PIPE)
    assert result.returncode and json.loads(result.stdout)["failed"] > 0, (name, result.stdout)
    return name, result.stdout.strip()


with ThreadPoolExecutor(max_workers=2) as pool:
    for name, summary in pool.map(run, cases):
        print(name, summary, flush=True)
