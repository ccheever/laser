#!/usr/bin/env python3
"""Compare deployed exports with Lean theorem literals, without running the exporter.

The supported Lean syntax is deliberately small; source changes outside this grammar
fail closed. This checks file equality, not Lean proofs: build the two proof modules
with Lean separately. All paths are relative to this script, so python3 -I works.
"""
# @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — authenticate every exported word and Image field.
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[3]
ALLOC = ROOT / "validator/Validator/Lower/FragmentV1Alloc"
TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|0x[0-9a-fA-F]+|[0-9]+|[A-Za-z_][A-Za-z0-9_\'.]*|:=|\+\+|[^\s]')
NAT = re.compile(r"0|[1-9][0-9]*")
WORD = re.compile(r"0x[0-9a-f]{8}")
SCALARS = ("entryOffset", "codeWords", "frameBytes", "frameAlign")


class CheckError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise CheckError(message)


def lean_tokens(text):
    """Skip nested Lean comments and keep strings opaque (no regex in comments)."""
    tokens = []
    i = 0
    while i < len(text):
        if text[i].isspace():
            i += 1
        elif text.startswith("--", i):
            end = text.find("\n", i)
            i = len(text) if end < 0 else end + 1
        elif text.startswith("/-", i):
            depth = 1
            i += 2
            while depth and i < len(text):
                if text.startswith("/-", i):
                    depth += 1
                    i += 2
                elif text.startswith("-/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
            require(depth == 0, "unterminated Lean comment")
        else:
            match = TOKEN.match(text, i)
            require(match is not None, f"invalid Lean token at byte {i}")
            tokens.append(match[0])
            i = match.end()
    return tokens


def theorem_rhs(tokens, name, field):
    starts = [i for i, t in enumerate(tokens[:-1])
              if t == "theorem" and tokens[i + 1] == name]
    require(len(starts) == 1, f"expected exactly one Lean theorem {name}")
    start = starts[0]
    header = ["theorem", name, ":", f"lexerImage.{field}", "="]
    require(tokens[start:start + 5] == header, f"unsupported statement for {name}")
    end = tokens.index(":=", start + 5)
    require(tokens[end + 1:end + 3] == ["by", "snapshot_rfl"],
            f"unsupported proof syntax for {name}")
    return tokens[start + 5:end]


def natural(text):
    require(NAT.fullmatch(text) is not None, f"expected decimal natural, got {text!r}")
    return int(text)


def comma_list(tokens, parse_item):
    require(tokens[:1] == ["["] and tokens[-1:] == ["]"], "expected Lean literal list")
    items = []
    i = 1
    while i < len(tokens) - 1:
        item, i = parse_item(tokens, i)
        items.append(item)
        if i == len(tokens) - 1:
            break
        require(tokens[i] == ",", "expected comma in Lean literal list")
        i += 1
        require(i < len(tokens) - 1, "trailing comma in Lean literal list")
    return items


def word_item(tokens, i):
    require(WORD.fullmatch(tokens[i]) is not None, f"invalid literal word {tokens[i]!r}")
    return tokens[i], i + 1


def pool_item(tokens, i):
    row = tokens[i:i + 7]
    require(len(row) == 7 and row[0] == "⟨" and row[2] == row[4] == "," and row[6] == "⟩",
            "unsupported Lean pool literal")
    require(re.fullmatch(r'"[A-Za-z0-9_$.-]+"', row[1]) is not None,
            "unsupported Lean pool name")
    return {"name": json.loads(row[1]), "offset": natural(row[3]), "bytes": natural(row[5])}, i + 7


def source_literals():
    words_source = lean_tokens((ALLOC / "Literal.lean").read_text())
    words = comma_list(theorem_rhs(words_source, "lexerImage_words_literal", "words"), word_item)
    count = theorem_rhs(words_source, "lexerImage_wordCount", "words.length")
    require(len(count) == 1 and natural(count[0]) == len(words), "Lean word count differs from literal")
    metadata = lean_tokens((ALLOC / "MetadataLiteral.lean").read_text())
    result = {"words": words}
    for field in SCALARS:
        rhs = theorem_rhs(metadata, f"lexerImage_{field}_literal", field)
        require(len(rhs) == 1, f"expected one literal for {field}")
        result[field] = natural(rhs[0])
    rhs = theorem_rhs(metadata, "lexerImage_codeBitmap_literal", "codeBitmap")
    require(len(rhs) == 7 and rhs[0] == rhs[4] == "List.replicate" and
            rhs[2:4] == ["true", "++"] and rhs[6] == "false", "unsupported Lean bitmap literal")
    code, padding = natural(rhs[1]), natural(rhs[5])
    require(code == result["codeWords"] and code + padding == len(words), "inconsistent Lean bitmap extent")
    result["codeBitmap"] = [True] * code + [False] * padding
    rhs = theorem_rhs(metadata, "lexerImage_poolOffsets_literal", "poolOffsets")
    result["pools"] = comma_list(rhs, pool_item)
    return result


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def provenance():
    # Encode/Export.lean: basenames sorted, UTF-8 name:size\n then exact bytes;
    # LexerS3.lean is appended after the frozen IR, rather than sorted with it.
    frozen = bytearray()
    for path in sorted((ROOT / "showcase/lexer/fragment/ir").glob("*.lean"), key=lambda p: p.name):
        data = path.read_bytes()
        frozen.extend(f"{path.name}:{len(data)}\n".encode())
        frozen.extend(data)
    source = ROOT / "validator/Validator/Showcase"
    data = (source / "LexerS3.lean").read_bytes()
    frozen.extend(f"LexerS3.lean:{len(data)}\n".encode())
    frozen.extend(data)
    return {"frozenProgramHash": sha256(frozen),
            "relationHash": sha256((source / "FragmentV1Relation.lean").read_bytes()),
            "machineHash": sha256((source / "FragmentV1Machine.lean").read_bytes())}


def literal_file(path):
    lines = [line.strip() for line in path.read_text().splitlines()
             if line.strip() and not line.lstrip().startswith("#")]
    require(lines and lines.pop(0) == "laser-arm64-words-v1", f"{path}: unknown words format")
    result = {}
    for field in SCALARS:
        row = lines.pop(0).split()
        require(len(row) == 2 and row[0] == field, f"{path}: expected {field}")
        result[field] = natural(row[1])
    row = lines.pop(0).split()
    require(row and row.pop(0) == "codeBitmap" and all(x in ("0", "1") for x in row),
            f"{path}: invalid codeBitmap")
    result["codeBitmap"] = [x == "1" for x in row]
    pools = []
    while lines and lines[0].startswith("pool "):
        row = lines.pop(0).split()
        require(len(row) == 4, f"{path}: invalid pool")
        pools.append({"name": row[1], "offset": natural(row[2]), "bytes": natural(row[3])})
    result["pools"] = pools
    require(lines and lines.pop(0) == "words", f"{path}: missing words delimiter")
    result["words"] = " ".join(lines).split()
    require(all(WORD.fullmatch(w) for w in result["words"]), f"{path}: invalid word")
    return result


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON field {key}")
        result[key] = value
    return result


def differences(expected, actual, label):
    if type(expected) is not type(actual):
        return [f"{label}: expected {type(expected).__name__}, got {type(actual).__name__}"]
    errors = []
    if isinstance(expected, dict):
        for key in sorted(expected.keys() | actual.keys()):
            if key not in expected:
                errors.append(f"{label}.{key}: unexpected field")
            elif key not in actual:
                errors.append(f"{label}.{key}: missing field")
            else:
                errors.extend(differences(expected[key], actual[key], f"{label}.{key}"))
    elif isinstance(expected, list):
        if len(expected) != len(actual):
            errors.append(f"{label}: expected {len(expected)} entries, got {len(actual)}")
        for i, (left, right) in enumerate(zip(expected, actual)):
            errors.extend(differences(left, right, f"{label}[{i}]"))
    elif expected != actual:
        errors.append(f"{label}: expected {expected!r}, got {actual!r}")
    return errors


def check(manifest, words):
    expected = source_literals()
    image_bytes = b"".join(int(w, 16).to_bytes(4, "little") for w in expected["words"])
    digest = sha256(image_bytes)
    errors = differences(expected, literal_file(words), "words")
    # These fields describe the fixed export schema/ABI, not projections of Image.
    expected.update({"format": "laser-arm64-image-v1", "symbol": "laser_lex_spans_d",
                     "entryRegisters": "x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames",
                     "resultRegisters": "x0=ntok x1=nref x2=consumed", "threshold": "$threshold",
                     "wordsSha256": digest, **provenance()})
    actual = json.loads(manifest.read_text(), object_pairs_hook=unique_object)
    errors.extend(differences(expected, actual, "manifest"))
    require(not errors, f"{len(errors)} difference(s):\n" + "\n".join(errors))
    return f"literal check passed: {len(expected['words'])} words, {len(image_bytes)} bytes; image SHA-256 {digest}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, default=ROOT / "showcase/lexer/arm-d/image/lexer-image.json")
    parser.add_argument("--words", type=Path, default=ROOT / "showcase/lexer/arm-d/image/lexer-image.words")
    args = parser.parse_args()
    try:
        print(check(args.manifest, args.words))
    except (CheckError, OSError, ValueError, IndexError) as error:
        print(f"LITERAL CHECK FAILED: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
