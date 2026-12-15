"""Change K only in scratch. Require a test failure, never a build failure."""
import json
import os
from pathlib import Path
import subprocess

scratch = Path(os.environ["TMPDIR"])
source = (scratch / "tests.lsrk").read_text()
cases = [
    ("grapheme", "tt_grapheme(cp)&15", "tt_grapheme(cp)&7"),
    ("indic", "tt_grapheme(cp)>>4", "tt_grapheme(cp)>>5"),
    ("unassigned", "tt_grapheme(cp)>>6)==1", "tt_grapheme(cp)>>6)==2"),
    ("punctuation", "tt_grapheme(cp)>>6)==2", "tt_grapheme(cp)>>6)==3"),
    ("mark", "tt_grapheme(cp)>>6)==3", "tt_grapheme(cp)>>6)==1"),
    ("pict", "bits: 1, index:)!=0", "bits: 1, index:)==0"),
    ("bidi", "TT_BIDI_VALUES[tag]", "TT_BIDI_VALUES[0]"),
    ("bracket", "kind==TT_BRACKET_Close", "kind==0"),
    ("mirror", "tt_bidi_mapping(cp)>>2", "tt_bidi_mapping(cp)>>3"),
    ("delta", "(cp<<2)+%entry", "(cp<<2)-%entry"),
    ("line", "TT_LINE_BREAK_VALUES[tag]", "TT_LINE_BREAK_VALUES[0]"),
    ("run", "runs>>16", "runs>>17"),
    ("version", "TT_UNICODE_VERSION[i]", "TT_UNICODE_VERSION[0]"),
    ("width", "TT_WIDTH_VALUES[tag]", "TT_WIDTH_VALUES[0]"),
]
for name, old, new in cases:
    assert source.count(old) == 1, old
    path = scratch / f"mutant_{name}.lsrk"
    path.write_text(source.replace(old, new))
    result = subprocess.run([os.environ["LASER"], "test", path, "--target=native64", "--json"],
                            text=True, stdout=subprocess.PIPE)
    print(name, result.stdout.strip())
    assert result.returncode and json.loads(result.stdout)["failed"] > 0
