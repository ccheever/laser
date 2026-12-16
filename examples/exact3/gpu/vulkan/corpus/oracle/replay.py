"""Record the exact classifier loans. Keep large PackedUpload frames intact."""
import hashlib
import json
import lzma
from pathlib import Path
import struct


def replay(g, here, capture):
    saved = here / "oracle/frames.xz"
    blocks = []
    for row in capture.read_text().splitlines():
        name, before, after, status = json.loads(row)
        assert name == "gv_commands_classify" and status == 0
        assert before[:4] == [99]*4 and before[4:] == after[4:]
        assert len(before) % 3 == 1 and not any(before[6::3])
        n = (len(before)-4)//3
        block = bytearray(struct.pack("<I4B", n, *after[:4]))
        for tag, value in zip(before[4::3], before[5::3]):
            block.extend(struct.pack("<BI", tag, value))
        blocks.append((n, block))
    raw = b"".join(data for _, data in blocks)
    if g.mode == "record":
        saved.write_bytes(lzma.compress(raw))
    assert raw and raw == lzma.decompress(saved.read_bytes())
    code = [(g.S/"unit.lsrk").read_text(), (here/"oracle/replay.lsrk").read_text()]
    for start in range(0, len(blocks), 128):
        batch = blocks[start:start+128]
        size = 4 + 3 * max(n for n, _ in batch)
        literal = "".join("\\x%02x" % b for _, data in batch for b in data)
        code.append(f'''pub fn test_gv_corpus_frames_{start}() -> bool:
	var q: FixedArray[u64, {size}]=fixed_new()
	return gv_corpus_replay(data:b"{literal}", edit q:q.as_mut_slice())
''')
    path = g.S/"replay.lsrk"
    path.write_text("\n".join(code))
    result = json.loads(g.run([g.laser, "test", path, "--json", "--pilot-fuel", "200000000"], "arms"))
    assert result["passed"] == len(code)-2
    return dict(tests=result["passed"], arms=result["arms"], vectors=len(blocks),
                sha256=hashlib.sha256(raw).hexdigest())
