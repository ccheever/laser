#!/usr/bin/env python3
"""Compare deployed exports with Lean theorem literals, without running the exporter.

The complete generated Lean skeleton is pinned, including imports and namespaces.
The receipt records the full local Lean source tree and build configuration.
The Cargo consumer runs Lean before checking this record. All paths are
relative to this script, so python3 -I works.
"""
# @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — authenticate every exported word and Image field.
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import subprocess


ROOT = Path(__file__).resolve().parents[3]
ALLOC = ROOT / "validator/Validator/Lower/FragmentV1Alloc"
TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|0x[0-9a-fA-F]+|[0-9]+|[A-Za-z_][A-Za-z0-9_\'.]*|:=|\+\+|[^\s]')
NAT = re.compile(r"0|[1-9][0-9]*")
WORD = re.compile(r"0x[0-9a-f]{8}")
SCALARS = ("entryOffset", "codeWords", "frameBytes", "frameAlign")
NAMESPACE = "Validator.Lower.FragmentV1Alloc"
RECEIPT = ROOT / "showcase/lexer/arm-d/image/literal-receipt.json"
RECEIPT_SOURCES = ("validator/Validator/Lower/FragmentV1Alloc/Literal.lean",
                   "validator/Validator/Lower/FragmentV1Alloc/MetadataLiteral.lean",
                   "validator/Validator/S3/Axioms.lean",
                   "validator/lean-toolchain", "validator/lakefile.toml",
                   "validator/lake-manifest.json")
RECEIPT_ROOTS = ("showcase/lexer/fragment/ir", "validator")
RECEIPT_WORDS = "showcase/lexer/arm-d/image/lexer-image.words"

S4_ALLOC = ROOT / "validator-s4homes/S4Homes"
S4_NAMESPACE = "Validator.Lower.FragmentV1.S4Homes"
S4_RECEIPT_ROOTS = (*RECEIPT_ROOTS, "validator-s4homes")
S4_RECEIPT_SOURCES = (*RECEIPT_SOURCES, "validator-s4homes/lean-toolchain",
                      "validator-s4homes/lakefile.toml", "validator-s4homes/lake-manifest.json")
S4_RECEIPT_WORDS = "showcase/lexer/arm-d/image/s4homes/lexer-image.words"
S4_SHA256 = "650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c"
S4_PROOF = ["rw", "[", "R1.lexerImage_eq", "]", "snapshot_rfl"]
RECIPE_ALLOC = S4_ALLOC / "Recipe"
RECIPE_NAMESPACE = S4_NAMESPACE + ".Recipe"
RECIPE_RECEIPT_WORDS = "showcase/lexer/arm-d/image/s4recipe/lexer-image.words"
RECIPE_SHA256 = "b742be3db0651fb600eb3388f7c99a142d9135f0294977ee420f8d94e2478b42"
RECIPE_PROOF = ["rw", "[", "lexerImage_eq", "]", "snapshot_rfl"]
V2R_ROOTS = ("showcase/lexer/arm-d/experiments", *S4_RECEIPT_ROOTS,
              "validator-s4shape", "validator-s4v2r")
V2R_SOURCES = (*S4_RECEIPT_SOURCES, *(
    f"{package}/{name}" for package in ("validator-s4shape", "validator-s4v2r")
    for name in ("lean-toolchain", "lakefile.toml", "lake-manifest.json")))
V2R_IMAGES = {
    "s4v2": ("V2", "shapeRecipeImage", "f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf"),
    "s4lite": ("Lite", "liteRecipeImage", "027b3c9eca126162507c393cca3c3a2643a0320f2031a2336242ede4be08b41c"),
}
# ImageCheck pins remain unchanged; new kernel literal theorems bind every field.
ROUTE_IMAGES = {
    "inline": ("SInline", "inlineRecipeImage", "Image", "891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c"),
    "promote": ("SPromote", "promotedImage", "Target", "a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a"),
    "clean": ("SClean", "cleanImage", "Image", "99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c"),
    "tune": ("STune", "tunedImage", "Image", "1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b"),
    "shape": ("SShape", "shapedImage", "Image", "19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480"),
    # @ref LLP 0002.003.001#714-the-direct-scan-image-proved — bind the complete direct-scan literal to the measured image.
    "dscan": ("SDscan", "dscanImage", "Image", "15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806"),
    # @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — bind SliceG's complete measured v2 array.
    "layout": ("Layout.Dscan", "layoutImage", "Integration.Image", "90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b"),
}
IMAGES = ("s3", "s4homes", "s4recipe", *V2R_IMAGES, *ROUTE_IMAGES)


def route_roots(image):
    names = list(ROUTE_IMAGES)
    return (*V2R_ROOTS, *(f"validator-{name}" for name in names[:names.index(image) + 1]))


def route_sources(roots):
    # @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — match Lean's tracked-plus-unignored source set; ignored drivers cannot change receipts.
    result = subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", *roots],
                            cwd=ROOT, check=True, capture_output=True)
    listed = [path for path in result.stdout.decode().split("\0") if path]
    # git lists a symlink without following it, so a linked file or directory
    # could supply sources that are never hashed. Refuse every one.
    for path in listed:
        parts = Path(path).parts
        for index in range(1, len(parts) + 1):
            require(not (ROOT / Path(*parts[:index])).is_symlink(), f"source inventory rejects symlink {path}")
    return {path for path in listed if path.endswith(".lean")}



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


def theorem_rhs(tokens, name, field, proof=("snapshot_rfl",), image_name="lexerImage"):
    starts = [i for i, t in enumerate(tokens[:-1])
              if t == "theorem" and tokens[i + 1] == name]
    require(len(starts) == 1, f"expected exactly one Lean theorem {name}")
    start = starts[0]
    header = ["theorem", name, ":", f"{image_name}.{field}", "="]
    require(tokens[start:start + 5] == header, f"unsupported statement for {name}")
    end = tokens.index(":=", start + 5)
    require(tokens[end + 1:end + 2 + len(proof)] == ["by", *proof],
            f"unsupported proof syntax for {name}")
    return tokens[start + 5:end]


def generated_declarations(text, module, fields, options, printed,
                           namespace=NAMESPACE, proof=("snapshot_rfl",), image_name="lexerImage", interleaved_prints=False):
    """Consume every non-comment token; no enclosing decoys or extra declarations."""
    tokens = lean_tokens(text)
    expected = ["import", module, "namespace", namespace]
    for option, value in options:
        expected.extend(["set_option", option, value])
    result = {}
    for name, field in fields:
        rhs = theorem_rhs(tokens, name, field, proof, image_name)
        result[field] = rhs
        expected.extend(["theorem", name, ":", f"{image_name}.{field}", "=", *rhs,
                         ":=", "by", *proof])
        if interleaved_prints:
            expected.extend(["#", "print", "axioms", name])
    for name in printed:
        expected.extend(["#", "print", "axioms", name])
    expected.extend(["end", namespace])
    require(tokens == expected, f"{module}: unsupported whole-file skeleton")
    return result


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


def source_literals(image="s3"):
    require(image in IMAGES, "unknown proved image")
    if image in ROUTE_IMAGES:
        return route_source_literals(image)
    s4 = image != "s3"
    recipe = image == "s4recipe"
    alloc = RECIPE_ALLOC if recipe else S4_ALLOC if s4 else ALLOC
    namespace = RECIPE_NAMESPACE if recipe else S4_NAMESPACE if s4 else NAMESPACE
    proof = RECIPE_PROOF if recipe else S4_PROOF if s4 else ["snapshot_rfl"]
    module = "S4Homes.Recipe.DeployedImage" if recipe else "S4Homes.R1"
    image_name = "lexerImage"
    options = [("maxRecDepth", "1000000"), ("maxHeartbeats", "0")]
    if image in V2R_IMAGES:
        variant, image_name, _ = V2R_IMAGES[image]
        alloc = ROOT / "validator-s4v2r/S4V2R" / variant
        namespace = f"S4V2R.{variant}"
        module = f"{namespace}.DeployedImage"
        proof = ["rw", "[", f"{image_name}_eq", "]", "snapshot_rfl"]
    word_options = options + ([("Elab.async", "false")] if image in V2R_IMAGES else [])
    printed = [f"{image_name}_words_literal"]
    if image in V2R_IMAGES:
        printed.append(f"{image_name}_wordCount")
    words_source = generated_declarations(
        (alloc / "Literal.lean").read_text(), module if s4 else f"{NAMESPACE}.Lexer",
        [(f"{image_name}_words_literal", "words"), (f"{image_name}_wordCount", "words.length")],
        word_options, printed, namespace, proof, image_name)
    words = comma_list(words_source["words"], word_item)
    count = words_source["words.length"]
    require(len(count) == 1 and natural(count[0]) == len(words), "Lean word count differs from literal")
    fields = ("entryOffset", "codeWords", "codeBitmap", "poolOffsets", "frameBytes", "frameAlign")
    declarations = [(f"{image_name}_{field}_literal", field) for field in fields]
    metadata = generated_declarations(
        (alloc / "MetadataLiteral.lean").read_text(), module if s4 else f"{NAMESPACE}.LexerData",
        declarations, options + [("Elab.async", "false")], [] if image in V2R_IMAGES else [name for name, _ in declarations],
        namespace, proof, image_name, image in V2R_IMAGES)
    return decoded_literals(words, metadata)


def route_source_literals(image):
    namespace, image_name, module, _ = ROUTE_IMAGES[image]
    fields = [(f"{image_name}_words_literal", "words"), (f"{image_name}_wordCount", "words.length")]
    fields += [(f"{image_name}_{field}_literal", field) for field in
               ("entryOffset", "codeWords", "codeBitmap", "poolOffsets", "frameBytes", "frameAlign")]
    source = ROOT / f"validator-{image}/{namespace.replace('.', '/')}/Integration/Literal.lean"
    values = generated_declarations(source.read_text(), f"{namespace}.{module}", fields,
        [("maxRecDepth", "1000000"), ("maxHeartbeats", "0"), ("Elab.async", "false")],
        [f"{image_name}_words_literal"], namespace, image_name=image_name)
    words = comma_list(values["words"], word_item)
    count = values["words.length"]
    require(len(count) == 1 and natural(count[0]) == len(words), "Lean word count differs from literal")
    return decoded_literals(words, values)


def decoded_literals(words, metadata):
    result = {"words": words}
    for field in SCALARS:
        rhs = metadata[field]
        require(len(rhs) == 1, f"expected one literal for {field}")
        result[field] = natural(rhs[0])
    rhs = metadata["codeBitmap"]
    require(len(rhs) == 7 and rhs[0] == rhs[4] == "List.replicate" and
            rhs[2:4] == ["true", "++"] and rhs[6] == "false", "unsupported Lean bitmap literal")
    code, padding = natural(rhs[1]), natural(rhs[5])
    require(code == result["codeWords"] and code + padding == len(words), "inconsistent Lean bitmap extent")
    result["codeBitmap"] = [True] * code + [False] * padding
    rhs = metadata["poolOffsets"]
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


def receipt_contents(words, image="s3"):
    require(image in IMAGES, "unknown proved image")
    s4 = image != "s3"
    recipe = image == "s4recipe"
    roots = V2R_ROOTS if image in V2R_IMAGES else S4_RECEIPT_ROOTS if s4 else RECEIPT_ROOTS
    sources = set(V2R_SOURCES if image in V2R_IMAGES else S4_RECEIPT_SOURCES if s4 else RECEIPT_SOURCES)
    if image in ROUTE_IMAGES:
        roots = route_roots(image)
        sources = route_sources(roots)
        for package in (root for root in roots if root.startswith("validator")):
            sources.update(f"{package}/{name}" for name in ("lean-toolchain", "lakefile.toml", "lake-manifest.json"))
    for directory in (() if image in ROUTE_IMAGES else roots):
        base = ROOT / directory
        require(base.is_dir(), f"missing audited source root {directory}")
        sources.update(str(path.relative_to(ROOT)) for path in base.rglob("*.lean")
                       if not any(part.startswith(".") for part in path.relative_to(base).parts))
    hashes = {source: sha256((ROOT / source).read_bytes()) for source in sorted(sources)}
    hashes[f"showcase/lexer/arm-d/image/{image}/lexer-image.words" if s4 else RECEIPT_WORDS] = sha256(words.read_bytes())
    return {"format": f"laser-{image}-literal-receipt-v1" if s4 else "laser-literal-receipt-v2",
            "sourceRoots": list(roots), "sha256": hashes}


def check(manifest, words, receipt=None, image="s3"):
    expected = source_literals(image)
    if receipt is None:
        receipt = ROOT / "showcase/lexer/arm-d/image" / (image if image != "s3" else "") / "literal-receipt.json"
    image_bytes = b"".join(int(w, 16).to_bytes(4, "little") for w in expected["words"])
    digest = sha256(image_bytes)
    if image == "s4homes":
        require(digest == S4_SHA256, "S4 literal differs from session 1 export SHA-256")
    if image == "s4recipe":
        require(digest == RECIPE_SHA256, "recipe literal differs from prototype export SHA-256")
    if image in V2R_IMAGES:
        require(digest == V2R_IMAGES[image][2], "V2 recipe literal differs from pinned prototype SHA-256")
    if image in ROUTE_IMAGES:
        require(digest == ROUTE_IMAGES[image][3], "route-(b) literal differs from its existing ImageCheck pin")
    errors = differences(expected, literal_file(words), "words")
    # These fields describe the fixed export schema/ABI, not projections of Image.
    expected.update({"format": "laser-arm64-image-v1", "symbol": "laser_lex_spans_d",
                     "entryRegisters": "x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames",
                     "resultRegisters": "x0=ntok x1=nref x2=consumed", "threshold": "$threshold",
                     "wordsSha256": digest, **provenance()})
    actual = json.loads(manifest.read_text(), object_pairs_hook=unique_object)
    errors.extend(differences(expected, actual, "manifest"))
    actual_receipt = json.loads(receipt.read_text(), object_pairs_hook=unique_object)
    errors.extend(differences(receipt_contents(words, image), actual_receipt, "receipt"))
    require(not errors, f"{len(errors)} difference(s):\n" + "\n".join(errors))
    return f"literal check passed: {len(expected['words'])} words, {len(image_bytes)} bytes; image SHA-256 {digest}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--image", choices=IMAGES, default="s3")
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--words", type=Path)
    parser.add_argument("--receipt", type=Path)
    args = parser.parse_args()
    directory = ROOT / "showcase/lexer/arm-d/image" / (args.image if args.image != "s3" else "")
    try:
        print(check(args.manifest or directory / "lexer-image.json",
                    args.words or directory / "lexer-image.words", args.receipt, args.image))
    except (CheckError, OSError, ValueError, IndexError) as error:
        print(f"LITERAL CHECK FAILED: {error}", file=sys.stderr)
        package = f"validator-{args.image}" if args.image in ROUTE_IMAGES else "validator-s4v2r" if args.image in V2R_IMAGES else "validator-s4homes" if args.image != "s3" else "validator"
        command = f"{args.image}-receipt" if args.image != "s3" else "literal-receipt"
        print(f"Regenerate with: (cd {package} && lake exe {command})", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
