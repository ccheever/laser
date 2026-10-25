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
    def setUp(self):
        self.manifest = json.loads((HERE / "image/lexer-image.json").read_text())
        self.words = (HERE / "image/lexer-image.words").read_text()
        self.temp = tempfile.TemporaryDirectory(prefix="laser-literal-")
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)

    def run_check(self, manifest=None, words=None, receipt=None):
        json_path = self.directory / "lexer-image.json"
        words_path = self.directory / "lexer-image.words"
        json_path.write_text(json.dumps(self.manifest if manifest is None else manifest))
        words_path.write_text(self.words if words is None else words)
        command = [sys.executable, "-I", str(CHECKER), "--manifest", str(json_path),
                   "--words", str(words_path)]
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
        self.assertIn("17785 words, 71140 bytes", result.stdout)
        self.assertIn("af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9", result.stdout)

    def test_one_word_in_both_files_even_with_updated_hash(self):
        # First code word, final code word, first pool word and last padded word.
        for index in (0, 17706, 17707, 17784):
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
        for field, value in (("name", "$wrong"), ("offset", 70832), ("bytes", 308)):
            with self.subTest(field=field):
                changed = copy.deepcopy(self.manifest)
                changed["pools"][0][field] = value
                pool = changed["pools"][0]
                words = self.words.replace("pool $threshold 70828 309", f"pool {pool['name']} {pool['offset']} {pool['bytes']}")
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
        alloc = API["ALLOC"]
        root = API["ROOT"]
        repository = self.directory / "repository"
        new_alloc = repository / alloc.relative_to(root)
        (repository / "showcase/lexer/fragment/ir").mkdir(parents=True)
        for source in API["RECEIPT_SOURCES"]:
            destination = repository / source
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes((root / source).read_bytes())
        for filename in ("Literal.lean", "MetadataLiteral.lean"):
            with self.subTest(file=filename):
                changed = copy.deepcopy(self.manifest)
                words = self.words
                canonical = f"{API['NAMESPACE']}.lexerImage"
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
                        text = text.replace(f"namespace {API['NAMESPACE']}",
                                            f"namespace {API['NAMESPACE']}\nnamespace Decoy\n{shadow}", 1)
                        text = text.replace(f"end {API['NAMESPACE']}",
                                            f"end Decoy\nend {API['NAMESPACE']}")
                    (new_alloc / source).write_text(text)
                manifest_path = self.directory / "lexer-image.json"
                words_path = self.directory / "lexer-image.words"
                receipt_path = self.directory / "literal-receipt.json"
                manifest_path.write_text(json.dumps(changed))
                words_path.write_text(words)
                provenance = {key: self.manifest[key] for key in API["provenance"]()}
                with mock.patch.dict(API["check"].__globals__, ROOT=repository, ALLOC=new_alloc,
                                     provenance=lambda: provenance):
                    # Even a matching receipt cannot authorize extra namespaces.
                    receipt_path.write_text(json.dumps(API["receipt_contents"](words_path)))
                    with self.assertRaisesRegex(ValueError, "whole-file skeleton"):
                        API["check"](manifest_path, words_path, receipt_path)

    def test_complete_generated_skeleton(self):
        alloc = API["ALLOC"]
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
                    with mock.patch.dict(API["source_literals"].__globals__, ALLOC=self.directory):
                        with self.assertRaisesRegex(ValueError, "whole-file skeleton"):
                            API["source_literals"]()

    def test_stale_receipt_for_every_source_and_words(self):
        receipt = json.loads(API["RECEIPT"].read_text())
        expected = API["receipt_contents"](HERE / "image/lexer-image.words")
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
        for source in sources:
            with self.subTest(source=source):
                target = API["ROOT"] / source
                def changed(path):
                    data = original(path)
                    return data + b"\n-- stale-receipt regression\n" if path == target else data
                with mock.patch.object(Path, "read_bytes", changed):
                    with self.assertRaisesRegex(ValueError, "receipt.sha256." + source):
                        API["check"](HERE / "image/lexer-image.json", HERE / "image/lexer-image.words")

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
                        API["check"](HERE / "image/lexer-image.json", HERE / "image/lexer-image.words")

    def test_missing_receipt(self):
        result = self.run_check(receipt=self.directory / "absent.json")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("LITERAL CHECK FAILED", result.stderr)
        self.assertIn("lake exe literal-receipt", result.stderr)

    def test_receipt_has_exact_schema(self):
        receipt = json.loads(API["RECEIPT"].read_text())
        path = self.directory / "literal-receipt.json"
        for changed in ({}, {**receipt, "extra": 0}, {**receipt, "format": "wrong"},
                        {**receipt, "sha256": {}}):
            with self.subTest(receipt=changed):
                path.write_text(json.dumps(changed))
                result = self.run_check(receipt=path)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("receipt.", result.stderr)


if __name__ == "__main__":
    unittest.main()
