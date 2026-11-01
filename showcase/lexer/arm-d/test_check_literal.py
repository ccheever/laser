#!/usr/bin/env python3
"""Acceptance regressions; invoke with python3 -I test_check_literal.py."""
# @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reject concordant but unauthenticated exports.
import copy
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest import mock


HERE = Path(__file__).resolve().parent
CHECKER = HERE / "check_literal.py"
API = runpy.run_path(str(CHECKER))


class LiteralCheckTests(unittest.TestCase):
    image = "s3"
    alloc_key = "ALLOC"
    namespace_key = "NAMESPACE"
    sources_key = "RECEIPT_SOURCES"
    receipt_command = "literal-receipt"
    image_directory = HERE / "image"
    word_count = 17785
    code_words = 17707
    pool_offset = 70828
    digest = "af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9"

    @property
    def alloc(self):
        return API[self.alloc_key]

    @property
    def receipt(self):
        return self.image_directory / "literal-receipt.json"

    def check(self, *args):
        return API["check"](*args, image=self.image)

    def setUp(self):
        self.manifest = json.loads((self.image_directory / "lexer-image.json").read_text())
        self.words = (self.image_directory / "lexer-image.words").read_text()
        self.temp = tempfile.TemporaryDirectory(prefix="laser-literal-")
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)

    def run_check(self, manifest=None, words=None, receipt=None):
        json_path = self.directory / "lexer-image.json"
        words_path = self.directory / "lexer-image.words"
        json_path.write_text(json.dumps(self.manifest if manifest is None else manifest))
        words_path.write_text(self.words if words is None else words)
        command = [sys.executable, "-I", str(CHECKER), "--manifest", str(json_path),
                   "--words", str(words_path), "--image", self.image]
        if receipt is not None:
            command.extend(["--receipt", str(receipt)])
        return subprocess.run(command, capture_output=True, text=True)

    def rejected(self, manifest, words, diagnostic):
        result = self.run_check(manifest, words)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("LITERAL CHECK FAILED", result.stderr)
        self.assertIn(diagnostic, result.stderr)

    def test_real_export_and_sha256(self):
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f"{self.word_count} words, {4 * self.word_count} bytes", result.stdout)
        self.assertIn(self.digest, result.stdout)

    def test_one_word_in_both_files_even_with_updated_hash(self):
        # First code word, final code word, first pool word and last padded word.
        for index in (0, self.code_words - 1, self.code_words, self.word_count - 1):
            for change_json, change_words in ((True, False), (False, True), (True, True)):
                with self.subTest(index=index, json=change_json, words=change_words):
                    changed = copy.deepcopy(self.manifest)
                    old = changed["words"][index]
                    new = f"0x{int(old, 16) ^ 1:08x}"
                    if change_json:
                        changed["words"][index] = new
                        data = b"".join(int(w, 16).to_bytes(4, "little") for w in changed["words"])
                        changed["wordsSha256"] = hashlib.sha256(data).hexdigest()
                    lines = self.words.splitlines()
                    if change_words:
                        lines[lines.index("words") + 1 + index] = new
                    self.rejected(changed, "\n".join(lines) + "\n", f"words[{index}]")

    def test_one_metadata_field_in_both_files(self):
        for field in ("entryOffset", "codeWords", "frameBytes", "frameAlign"):
            for change_json, change_words in ((True, False), (False, True), (True, True)):
                with self.subTest(field=field, json=change_json, words=change_words):
                    changed = copy.deepcopy(self.manifest)
                    old = changed[field]
                    if change_json:
                        changed[field] += 4
                    words = self.words.replace(f"{field} {old}\n", f"{field} {old + 4}\n") if change_words else self.words
                    self.rejected(changed, words, field)

    def test_bitmap_and_each_pool_field_in_both_files(self):
        changed = copy.deepcopy(self.manifest)
        changed["codeBitmap"][0] = False
        self.rejected(changed, self.words.replace("codeBitmap 1", "codeBitmap 0", 1), "codeBitmap[0]")
        for field, value in (("name", "$wrong"), ("offset", self.pool_offset + 4), ("bytes", 308)):
            with self.subTest(field=field):
                changed = copy.deepcopy(self.manifest)
                changed["pools"][0][field] = value
                pool = changed["pools"][0]
                words = self.words.replace(f"pool $threshold {self.pool_offset} 309", f"pool {pool['name']} {pool['offset']} {pool['bytes']}")
                self.rejected(changed, words, f"pools[0].{field}")

    def test_every_other_manifest_field(self):
        image_fields = {"words", "codeBitmap", "pools", "entryOffset", "codeWords", "frameBytes", "frameAlign"}
        for field in self.manifest.keys() - image_fields:
            with self.subTest(field=field):
                changed = copy.deepcopy(self.manifest)
                changed[field] = "WRONG"
                self.rejected(changed, self.words, f"manifest.{field}")

    def test_missing_extra_duplicate_and_wrong_type(self):
        for field in self.manifest:
            with self.subTest(missing=field):
                changed = copy.deepcopy(self.manifest)
                del changed[field]
                self.rejected(changed, self.words, f"manifest.{field}: missing")
        changed = copy.deepcopy(self.manifest)
        changed["extra"] = 0
        self.rejected(changed, self.words, "unexpected field")
        changed = copy.deepcopy(self.manifest)
        changed["entryOffset"] = False  # Python bool == 0 must not pass.
        self.rejected(changed, self.words, "expected int, got bool")
        with self.assertRaisesRegex(ValueError, "duplicate JSON field"):
            json.loads('{"entryOffset":0,"entryOffset":4}', object_pairs_hook=API["unique_object"])

    def test_truncated_words_file(self):
        for words in ("", "laser-arm64-words-v1\n", self.words.rsplit("\n", 2)[0] + "\n"):
            self.rejected(self.manifest, words, "LITERAL CHECK FAILED")

    def test_lean_parser_ignores_comments_and_rejects_changed_grammar(self):
        declaration = "theorem lexerImage_entryOffset_literal : lexerImage.entryOffset = 0 := by snapshot_rfl"
        tokens = API["lean_tokens"]("/- /- nested -/ " + declaration + " -/\n-- " + declaration + "\n" + declaration)
        rhs = API["theorem_rhs"](tokens, "lexerImage_entryOffset_literal", "entryOffset")
        self.assertEqual(rhs, ["0"])
        with self.assertRaisesRegex(ValueError, "exactly one Lean theorem"):
            API["theorem_rhs"](tokens + tokens, "lexerImage_entryOffset_literal", "entryOffset")
        with self.assertRaisesRegex(ValueError, "unsupported statement"):
            API["theorem_rhs"](API["lean_tokens"](declaration.replace("lexerImage.entryOffset", "unrelated.entryOffset")),
                               "lexerImage_entryOffset_literal", "entryOffset")

    def test_namespace_shadowing_decoy(self):
        alloc = self.alloc
        root = API["ROOT"]
        repository = self.directory / "repository"
        new_alloc = repository / alloc.relative_to(root)
        new_alloc.mkdir(parents=True, exist_ok=True)
        (repository / "showcase/lexer/fragment/ir").mkdir(parents=True)
        for source in API[self.sources_key]:
            destination = repository / source
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes((root / source).read_bytes())
        for filename in ("Literal.lean", "MetadataLiteral.lean"):
            with self.subTest(file=filename):
                changed = copy.deepcopy(self.manifest)
                words = self.words
                namespace = API[self.namespace_key]
                canonical = f"{namespace}.lexerImage"
                if filename == "Literal.lean":
                    old = changed["words"][0]
                    new = f"0x{int(old, 16) ^ 1:08x}"
                    changed["words"][0] = new
                    changed["wordsSha256"] = hashlib.sha256(b"".join(
                        int(w, 16).to_bytes(4, "little") for w in changed["words"])).hexdigest()
                    words = words.replace(old, new, 1)
                    shadow = f"def lexerImage := {{ {canonical} with words := [" + ", ".join(changed["words"]) + "] }"
                else:
                    changed["frameAlign"] = 32
                    words = words.replace("frameAlign 16\n", "frameAlign 32\n")
                    shadow = f"def lexerImage := {{ {canonical} with frameAlign := 32 }}"
                for source in ("Literal.lean", "MetadataLiteral.lean"):
                    text = (alloc / source).read_text()
                    if source == filename:
                        # Same-spelled theorems and concordant altered exports
                        # refer to this local image rather than the compiled one.
                        if filename == "Literal.lean":
                            text = text.replace(old, new, 1)
                        else:
                            text = text.replace("lexerImage.frameAlign = 16", "lexerImage.frameAlign = 32")
                        text = text.replace(f"namespace {namespace}",
                                            f"namespace {namespace}\nnamespace Decoy\n{shadow}", 1)
                        text = text.replace(f"end {namespace}",
                                            f"end Decoy\nend {namespace}")
                    (new_alloc / source).write_text(text)
                manifest_path = self.directory / "lexer-image.json"
                words_path = self.directory / "lexer-image.words"
                receipt_path = self.directory / "literal-receipt.json"
                manifest_path.write_text(json.dumps(changed))
                words_path.write_text(words)
                provenance = {key: self.manifest[key] for key in API["provenance"]()}
                with mock.patch.dict(API["check"].__globals__, {"ROOT": repository,
                                     self.alloc_key: new_alloc,
                                     "provenance": lambda: provenance}):
                    # Even a matching receipt cannot authorize extra namespaces.
                    receipt_path.write_text(json.dumps(API["receipt_contents"](words_path, self.image)))
                    with self.assertRaisesRegex(ValueError, "whole-file skeleton"):
                        self.check(manifest_path, words_path, receipt_path)

    def test_complete_generated_skeleton(self):
        alloc = self.alloc
        for original in ("Literal.lean", "MetadataLiteral.lean"):
            text = (alloc / original).read_text()
            mutations = (text.replace("import ", "import Decoy\nimport ", 1),
                         text.replace("set_option maxHeartbeats 0", "set_option maxHeartbeats 1"),
                         text + "\ndef extra := 0\n")
            for changed in mutations:
                with self.subTest(file=original, mutation=changed[:50]):
                    for source in ("Literal.lean", "MetadataLiteral.lean"):
                        (self.directory / source).write_text(changed if source == original
                                                            else (alloc / source).read_text())
                    with mock.patch.dict(API["source_literals"].__globals__,
                                         {self.alloc_key: self.directory}):
                        with self.assertRaisesRegex(ValueError, "whole-file skeleton"):
                            API["source_literals"](self.image)

    def test_stale_receipt_for_every_source_and_words(self):
        receipt = json.loads(self.receipt.read_text())
        expected = API["receipt_contents"](self.image_directory / "lexer-image.words", self.image)
        for source in receipt["sha256"]:
            with self.subTest(source=source):
                changed = copy.deepcopy(receipt)
                changed["sha256"][source] = "0" * 64
                errors = API["differences"](expected, changed, "receipt")
                self.assertEqual(len(errors), 1)
                self.assertIn(f"receipt.sha256.{source}", errors[0])

    def test_proof_and_configuration_edits_make_receipt_stale(self):
        # Mutate reads in a restored virtual filesystem, never the shared IR.
        original = Path.read_bytes
        sources = ("validator/Validator/S3.lean",
                   "showcase/lexer/fragment/ir/F0000.lean",
                   "showcase/lexer/fragment/ir/ZContract.lean",
                   "validator/lean-toolchain", "validator/lakefile.toml",
                   "validator/lake-manifest.json")
        if self.image != "s3":
            sources += ("validator-s4homes/S4Homes/Attempt.lean",
                        "validator-s4homes/S4Homes/R1/Actual.lean",
                        "validator-s4homes/S4Homes/R1/Snapshots.lean",
                        "validator-s4homes/S4Homes/R1/ImageSnapshot.lean",
                        "validator-s4homes/lean-toolchain", "validator-s4homes/lakefile.toml",
                        "validator-s4homes/lake-manifest.json")
        if self.image == "s4recipe":
            sources += ("validator-s4homes/S4Homes/Recipe/Headline.lean",
                        "validator-s4homes/S4Homes/Recipe/Rows.lean",
                        "validator-s4homes/S4Homes/Recipe/R1/Snapshots.lean",
                        "validator-s4homes/S4Homes/Recipe/R1/ImageSnapshot.lean")
        for source in sources:
            with self.subTest(source=source):
                target = API["ROOT"] / source
                def changed(path):
                    data = original(path)
                    return data + b"\n-- stale-receipt regression\n" if path == target else data
                with mock.patch.object(Path, "read_bytes", changed):
                    with self.assertRaisesRegex(ValueError, "receipt.sha256." + source):
                        self.check(self.image_directory / "lexer-image.json", self.image_directory / "lexer-image.words")

    def test_receipt_tracks_added_and_removed_lean_sources(self):
        original_glob = Path.rglob
        original_read = Path.read_bytes
        added = API["ROOT"] / "validator/Validator/S3/AddedProbe.lean"
        removed = API["ROOT"] / "showcase/lexer/fragment/ir/ZContract.lean"
        for adding in (True, False):
            with self.subTest(adding=adding):
                def files(path, pattern):
                    found = list(original_glob(path, pattern))
                    if path == API["ROOT"] / "validator" and adding:
                        found.append(added)
                    return iter(p for p in found if adding or p != removed)
                def contents(path):
                    return b"def probe := true\n" if path == added else original_read(path)
                with mock.patch.object(Path, "rglob", files), mock.patch.object(Path, "read_bytes", contents):
                    with self.assertRaisesRegex(ValueError, "receipt.sha256.*(missing|unexpected) field"):
                        self.check(self.image_directory / "lexer-image.json", self.image_directory / "lexer-image.words")

    def test_missing_receipt(self):
        result = self.run_check(receipt=self.directory / "absent.json")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("LITERAL CHECK FAILED", result.stderr)
        self.assertIn("lake exe " + self.receipt_command, result.stderr)

    def test_receipt_has_exact_schema(self):
        receipt = json.loads(self.receipt.read_text())
        path = self.directory / "literal-receipt.json"
        for changed in ({}, {**receipt, "extra": 0}, {**receipt, "format": "wrong"},
                        {**receipt, "sha256": {}}):
            with self.subTest(receipt=changed):
                path.write_text(json.dumps(changed))
                result = self.run_check(receipt=path)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("receipt.", result.stderr)


class S4LiteralCheckTests(LiteralCheckTests):
    image = "s4homes"
    alloc_key = "S4_ALLOC"
    namespace_key = "S4_NAMESPACE"
    sources_key = "S4_RECEIPT_SOURCES"
    receipt_command = "s4homes-receipt"
    image_directory = HERE / "image/s4homes"
    word_count = 11542
    code_words = 11464
    pool_offset = 45856
    digest = "650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c"

    def test_s3_and_s4_receipts_and_exports_cannot_be_substituted(self):
        for manifest, words, receipt, image in (
            (HERE / "image/lexer-image.json", HERE / "image/lexer-image.words", self.receipt, self.image),
            (self.image_directory / "lexer-image.json", self.image_directory / "lexer-image.words",
             HERE / "image/literal-receipt.json", self.image),
            (self.image_directory / "lexer-image.json", self.image_directory / "lexer-image.words",
             self.receipt, "s3")):
            with self.subTest(image=image, receipt=receipt):
                with self.assertRaises(ValueError):
                    API["check"](manifest, words, receipt, image)

    def test_sibling_added_and_removed_sources_invalidate_receipt(self):
        original_glob = Path.rglob
        original_read = Path.read_bytes
        added = API["ROOT"] / "validator-s4homes/S4Homes/AddedProbe.lean"
        removed = API["ROOT"] / "validator-s4homes/S4Homes/Attempt.lean"
        for adding in (True, False):
            def files(path, pattern):
                found = list(original_glob(path, pattern))
                if path == API["ROOT"] / "validator-s4homes" and adding:
                    found.append(added)
                return iter(p for p in found if adding or p != removed)
            def contents(path):
                return b"def probe := true\n" if path == added else original_read(path)
            with self.subTest(adding=adding), mock.patch.object(Path, "rglob", files), mock.patch.object(Path, "read_bytes", contents):
                with self.assertRaisesRegex(ValueError, "receipt.sha256.*(missing|unexpected) field"):
                    self.check(self.image_directory / "lexer-image.json", self.image_directory / "lexer-image.words")


class RecipeLiteralCheckTests(S4LiteralCheckTests):
    image = "s4recipe"
    alloc_key = "RECIPE_ALLOC"
    namespace_key = "RECIPE_NAMESPACE"
    receipt_command = "s4recipe-receipt"
    image_directory = HERE / "image/s4recipe"
    word_count = 10024
    code_words = 9946
    pool_offset = 39784
    digest = "b742be3db0651fb600eb3388f7c99a142d9135f0294977ee420f8d94e2478b42"

    def test_recipe_and_homes_exports_and_receipts_cannot_be_substituted(self):
        for selected, other in (("s4recipe", "s4homes"), ("s4homes", "s4recipe")):
            directory = HERE / "image" / selected
            other_directory = HERE / "image" / other
            for manifest, words, receipt in (
                (other_directory / "lexer-image.json", other_directory / "lexer-image.words",
                 directory / "literal-receipt.json"),
                (directory / "lexer-image.json", directory / "lexer-image.words",
                 other_directory / "literal-receipt.json")):
                with self.subTest(selected=selected, manifest=manifest, receipt=receipt):
                    with self.assertRaises(ValueError):
                        API["check"](manifest, words, receipt, selected)

    def test_recipe_added_and_removed_sources_invalidate_receipt(self):
        original_glob = Path.rglob
        original_read = Path.read_bytes
        added = API["ROOT"] / "validator-s4homes/S4Homes/Recipe/AddedProbe.lean"
        removed = API["ROOT"] / "validator-s4homes/S4Homes/Recipe/Rows.lean"
        for adding in (True, False):
            def files(path, pattern):
                found = list(original_glob(path, pattern))
                if path == API["ROOT"] / "validator-s4homes" and adding:
                    found.append(added)
                return iter(p for p in found if adding or p != removed)
            def contents(path):
                return b"def probe := true\n" if path == added else original_read(path)
            with self.subTest(adding=adding), mock.patch.object(Path, "rglob", files), mock.patch.object(Path, "read_bytes", contents):
                with self.assertRaisesRegex(ValueError, "receipt.sha256.*(missing|unexpected) field"):
                    self.check(self.image_directory / "lexer-image.json", self.image_directory / "lexer-image.words")


class V2RecipeLiteralCheckTests(unittest.TestCase):
    images = ("s4v2", "s4lite")

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="laser-v2-literal-")
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)

    def paths(self, image):
        directory = HERE / "image" / image
        return tuple(directory / name for name in
                     ("lexer-image.json", "lexer-image.words", "literal-receipt.json"))

    def test_real_exports_and_pinned_hashes(self):
        for image in self.images:
            with self.subTest(image=image):
                self.assertIn(API["V2R_IMAGES"][image][2], API["check"](*self.paths(image), image))

    def test_code_pool_and_padding_corruption_in_concordant_exports(self):
        for image in self.images:
            manifest, words, receipt = self.paths(image)
            original = json.loads(manifest.read_text())
            for index in (0, original["codeWords"] - 1, original["codeWords"], len(original["words"]) - 1):
                with self.subTest(image=image, index=index):
                    changed = copy.deepcopy(original)
                    changed["words"][index] = f"0x{int(changed['words'][index], 16) ^ 1:08x}"
                    changed["wordsSha256"] = hashlib.sha256(b"".join(
                        int(w, 16).to_bytes(4, "little") for w in changed["words"])).hexdigest()
                    lines = words.read_text().splitlines()
                    lines = lines[:lines.index("words") + 1] + changed["words"]
                    a, b = self.directory / "image.json", self.directory / "image.words"
                    a.write_text(json.dumps(changed)); b.write_text("\n".join(lines) + "\n")
                    with self.assertRaisesRegex(ValueError, f"words\\[{index}\\]"):
                        API["check"](a, b, receipt, image)

    def test_metadata_corruption(self):
        for image in self.images:
            manifest, words, receipt = self.paths(image)
            for field in ("entryOffset", "codeWords", "frameBytes", "frameAlign", "codeBitmap", "pools"):
                with self.subTest(image=image, field=field):
                    changed = json.loads(manifest.read_text())
                    if field == "codeBitmap": changed[field][0] = False
                    elif field == "pools": changed[field][0]["offset"] += 4
                    else: changed[field] += 4
                    destination = self.directory / "image.json"
                    destination.write_text(json.dumps(changed))
                    with self.assertRaisesRegex(ValueError, "manifest." + field):
                        API["check"](destination, words, receipt, image)

    def test_pairwise_image_and_receipt_substitution(self):
        for selected in self.images:
            manifest, words, receipt = self.paths(selected)
            for other in API["IMAGES"]:
                if selected == other: continue
                directory = HERE / "image" / (other if other != "s3" else "")
                with self.subTest(selected=selected, other=other):
                    with self.assertRaises(ValueError):
                        API["check"](directory / "lexer-image.json", directory / "lexer-image.words", receipt, selected)
                    with self.assertRaises(ValueError):
                        API["check"](manifest, words, directory / "literal-receipt.json", selected)

    def test_whole_file_skeleton_and_namespace_decoys(self):
        original = Path.read_text
        for image in self.images:
            variant, name, _ = API["V2R_IMAGES"][image]
            for filename in ("Literal.lean", "MetadataLiteral.lean"):
                target = API["ROOT"] / "validator-s4v2r/S4V2R" / variant / filename
                text = original(target)
                for changed in (text + "\ndef extra := 0\n",
                                text.replace(f"namespace S4V2R.{variant}", f"namespace S4V2R.{variant}.Decoy"),
                                text.replace("set_option maxHeartbeats 0", "set_option maxHeartbeats 1"),
                                text.replace(name + ".", "unrelated.", 1)):
                    def read(path, *args, **kwargs):
                        return changed if path == target else original(path, *args, **kwargs)
                    with self.subTest(image=image, file=filename), mock.patch.object(Path, "read_text", read):
                        with self.assertRaises(ValueError): API["source_literals"](image)

    def test_all_additional_proof_roots_and_configurations_are_bound(self):
        original = Path.read_bytes
        sources = ("showcase/lexer/arm-d/experiments/ShapeRewrite.lean",
                   "validator-s4shape/S4Shape/V2/Program.lean",
                   "validator-s4v2r/S4V2R/Axioms.lean",
                   "validator-s4v2r/S4V2R/Lite/Assembly.lean",
                   "validator-s4shape/lakefile.toml", "validator-s4shape/lean-toolchain",
                   "validator-s4shape/lake-manifest.json", "validator-s4v2r/lakefile.toml",
                   "validator-s4v2r/lean-toolchain", "validator-s4v2r/lake-manifest.json")
        for image in self.images:
            for source in sources:
                target = API["ROOT"] / source
                def read(path):
                    data = original(path)
                    return data + b"\n-- stale receipt\n" if path == target else data
                with self.subTest(image=image, source=source), mock.patch.object(Path, "read_bytes", read):
                    with self.assertRaisesRegex(ValueError, "receipt.sha256." + source):
                        API["check"](*self.paths(image), image)

    def test_added_and_deleted_sources_in_each_new_root(self):
        original_glob, original_read = Path.rglob, Path.read_bytes
        for image in self.images:
            for root in ("showcase/lexer/arm-d/experiments", "validator-s4shape", "validator-s4v2r"):
                base = API["ROOT"] / root
                removed = next(p for p in base.rglob("*.lean")
                               if not any(part.startswith(".") for part in p.relative_to(base).parts))
                added = base / "AddedProbe.lean"
                for adding in (True, False):
                    def files(path, pattern):
                        found = list(original_glob(path, pattern))
                        if path == base and adding: found.append(added)
                        return iter(p for p in found if adding or p != removed)
                    def read(path): return b"def probe := true\n" if path == added else original_read(path)
                    with self.subTest(image=image, root=root, adding=adding), mock.patch.object(Path, "rglob", files), mock.patch.object(Path, "read_bytes", read):
                        with self.assertRaisesRegex(ValueError, "receipt.sha256.*(missing|unexpected) field"):
                            API["check"](*self.paths(image), image)


class RouteLiteralCheckTests(V2RecipeLiteralCheckTests):
    images = tuple(API["ROUTE_IMAGES"])

    def test_real_exports_and_pinned_hashes(self):
        for image in self.images:
            with self.subTest(image=image):
                self.assertIn(API["ROUTE_IMAGES"][image][3], API["check"](*self.paths(image), image))

    def test_whole_file_skeleton_and_namespace_decoys(self):
        original = Path.read_text
        for image in self.images:
            namespace, name, _, _ = API["ROUTE_IMAGES"][image]
            target = API["ROOT"] / f"validator-{image}/{namespace.replace('.', '/')}/Integration/Literal.lean"
            text = original(target)
            for changed in (text + "\ndef extra := 0\n",
                            text.replace(f"namespace {namespace}", f"namespace {namespace}.Decoy"),
                            text.replace("set_option maxHeartbeats 0", "set_option maxHeartbeats 1"),
                            text.replace(name + ".", "unrelated.", 1),
                            text.replace("snapshot_rfl", "rfl", 1)):
                def read(path, *args, **kwargs):
                    return changed if path == target else original(path, *args, **kwargs)
                with self.subTest(image=image), mock.patch.object(Path, "read_text", read):
                    with self.assertRaises(ValueError): API["source_literals"](image)

    def test_all_additional_proof_roots_and_configurations_are_bound(self):
        original = Path.read_bytes
        for image in self.images:
            sources = ["showcase/lexer/fragment/ir/ZContract.lean", "validator/Validator/S3.lean"]
            for package in API["route_roots"](image):
                if not package.startswith("validator-"): continue
                namespace = {"validator-inline": "SInline", "validator-promote": "SPromote",
                             "validator-clean": "SClean", "validator-tune": "STune", "validator-shape": "SShape", "validator-dscan": "SDscan", "validator-layout": "Layout/Dscan"}.get(package)
                if namespace:
                    sources += [f"{package}/{namespace}/Integration/Literal.lean",
                                f"{package}/{namespace}/Integration/Axioms.lean"]
                sources += [f"{package}/{name}" for name in ("lean-toolchain", "lakefile.toml", "lake-manifest.json")]
            for source in sources:
                target = API["ROOT"] / source
                def read(path):
                    data = original(path)
                    return data + b"\n-- stale receipt\n" if path == target else data
                with self.subTest(image=image, source=source), mock.patch.object(Path, "read_bytes", read):
                    with self.assertRaisesRegex(ValueError, "receipt.sha256." + source):
                        API["check"](*self.paths(image), image)

    def test_added_and_deleted_sources_in_each_new_root(self):
        original = Path.read_bytes
        for image in self.images:
            roots = API["route_roots"](image)
            sources = API["route_sources"](roots)
            for root in roots:
                removed = next(source for source in sources if source.startswith(root + "/"))
                added = root + "/AddedProbe.lean"
                for adding in (True, False):
                    changed = sources | {added} if adding else sources - {removed}
                    def read(path): return b"def probe := true\n" if path == API["ROOT"] / added else original(path)
                    with self.subTest(image=image, root=root, adding=adding), \
                         mock.patch.dict(API["receipt_contents"].__globals__, {"route_sources": lambda _: changed}), \
                         mock.patch.object(Path, "read_bytes", read):
                        with self.assertRaisesRegex(ValueError, "receipt.sha256.*(missing|unexpected) field"):
                            API["check"](*self.paths(image), image)

    def test_pool_and_zero_gap_corruption(self):
        for image in self.images:
            manifest, words, receipt = self.paths(image)
            original = json.loads(manifest.read_text())
            for index in {original["codeWords"], original["pools"][0]["offset"] // 4}:
                changed = copy.deepcopy(original)
                changed["words"][index] = f"0x{int(changed['words'][index], 16) ^ 1:08x}"
                changed["wordsSha256"] = hashlib.sha256(b"".join(
                    int(w, 16).to_bytes(4, "little") for w in changed["words"])).hexdigest()
                lines = words.read_text().splitlines()
                lines = lines[:lines.index("words") + 1] + changed["words"]
                a, b = self.directory / "image.json", self.directory / "image.words"
                a.write_text(json.dumps(changed)); b.write_text("\n".join(lines) + "\n")
                with self.subTest(image=image, index=index), self.assertRaises(ValueError):
                    API["check"](a, b, receipt, image)


if __name__ == "__main__":
    unittest.main()
