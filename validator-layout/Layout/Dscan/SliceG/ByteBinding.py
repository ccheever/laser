#!/usr/bin/env python3
"""[observed] Offline audit of the literal v2 checker inputs and handoff files."""
# @ref LLP 0002.003#34-producers — bind the literal checker inputs to the hand-off files byte for byte.

from pathlib import Path
import hashlib
import json
import re


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
HANDOFF = ROOT / "showcase/lexer/arm-d/image/dscan-layout-unproved"
EXPECTED_PAYLOAD = "90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b"
FROZEN_SHA256 = {
    "Checker.lean": "1c6911e69fadcfa6d40c54d3e1c2d3ac665be6bd4d4cc91796240d9407c36f69",
    "Relation.lean": "d6cfbc915d7def5c45d8256071675db1dab1656093eaae64489af37d3b006b0c",
    "Slices.lean": "9ab2d43fb9e0bba2e9e85bb93bfcdd4aff63159c463190f71462d25d55087bdf",
    "Assembly.lean": "6564e93af6c481ffcf4594af45de1c99961b9f03d9b3f78724c1ac0e80687224",
}


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def exported_words(path):
    text = path.read_text()
    header, payload = text.split("\nwords\n")
    return header.splitlines(), [int(word, 16) for word in payload.split()]


def payload_bytes(words):
    return b"".join(word.to_bytes(4, "little") for word in words)


def audit():
    for name, expected in FROZEN_SHA256.items():
        assert sha256((HERE.parent / name).read_bytes()) == expected, f"Frozen source differs: {name}"
    metadata, exported = exported_words(HANDOFF / "lexer-image.words")
    handoff_map = json.loads((HANDOFF / "block-map.json").read_text())
    source = (HERE / "Words.lean").read_text().split("def wordChunks", 1)[1]
    literal_words = [int(word, 16) for word in re.findall(r"0x[0-9a-fA-F]+", source)]
    assert literal_words == exported, "Lean literal words differ from handoff payload"
    digest = sha256(payload_bytes(literal_words))
    assert digest == handoff_map["newSha256"] == EXPECTED_PAYLOAD

    source = (HERE / "Map.lean").read_text()
    block_source = source.split("def blocks", 1)[1].split("def order", 1)[0]
    literal_blocks = [
        dict(oldStart=int(old), words=int(count), newStart=int(new), edit=edit)
        for old, count, new, edit in re.findall(
            r"⟨(\d+), (\d+), (\d+), \.(\w+)⟩", block_source
        )
    ]
    normative_blocks = [
        {key: block[key] for key in ("oldStart", "words", "newStart", "edit")}
        for block in handoff_map["blocks"]
    ]
    assert literal_blocks == normative_blocks, "Lean literal blocks differ from handoff map"
    for field in ("order", "positions"):
        literal = source.split(f"def {field} : Array Nat := #[", 1)[1].split("]", 1)[0]
        assert [int(value) for value in re.findall(r"\d+", literal)] == handoff_map[field]
    for field in ("oldCodeWords", "newCodeWords", "oldEntry", "newEntry"):
        literal = re.search(rf"  {field} := (\d+)", source)
        assert literal and int(literal.group(1)) == handoff_map[field]

    file_hashes = {}
    for line in (HANDOFF / "SHA256SUMS").read_text().splitlines():
        expected, filename = line.split()
        actual = sha256((HANDOFF / filename).read_bytes())
        assert actual == expected, f"File digest differs for {filename}"
        file_hashes[filename] = actual

    old_path = ROOT / "showcase/lexer/arm-d/image/dscan/lexer-image.words"
    _, old_words = exported_words(old_path)
    old_digest = sha256(payload_bytes(old_words))
    assert old_digest == handoff_map["oldSha256"]
    old_literal = (HERE / "PinnedOld.lean").read_text().split("def pinnedOldChunks", 1)[1]
    old_literal = old_literal.split("theorem old_chunks_pinned", 1)[0]
    assert [int(word, 16) for word in re.findall(r"0x[0-9a-fA-F]+", old_literal)] == old_words
    assert old_words[handoff_map["oldCodeWords"]:] == exported[handoff_map["newCodeWords"]:]
    assert len(exported) == 5948 and len(old_words) == 6105
    assert len(literal_blocks) == 940

    fields = {line.split()[0]: line.split()[1:] for line in metadata[1:]}
    assert fields["entryOffset"] == [str(4 * handoff_map["newEntry"])]
    assert fields["codeWords"] == [str(handoff_map["newCodeWords"])]
    assert fields["frameBytes"] == ["25904"]
    assert fields["frameAlign"] == ["16"]
    assert fields["codeBitmap"] == ["1"] * 4266 + ["0"] * 1682
    assert fields["pool"] == ["$threshold", "23480", "309"]

    return {
        "evidence": "[observed] Offline byte-for-byte literal audit; not a kernel SHA-256 theorem.",
        "handoffDirectory": str(HANDOFF.relative_to(ROOT)),
        "fileSha256": file_hashes,
        "payloadSha256": digest,
        "oldPayloadSha256": old_digest,
        "words": len(exported),
        "oldWords": len(old_words),
        "blocks": len(literal_blocks),
        "oldCodeWords": 4423,
        "newCodeWords": 4266,
        "suffixBytes": 6728,
        "thresholdOffset": 23480,
        "thresholdBytes": 309,
        "literalSourceSha256": {
            name: sha256((HERE / name).read_bytes())
            for name in ("Words.lean", "Map.lean", "PinnedOld.lean")
        },
        "frozenSourceSha256": FROZEN_SHA256,
    }


if __name__ == "__main__":
    print(json.dumps(audit(), indent=2))
