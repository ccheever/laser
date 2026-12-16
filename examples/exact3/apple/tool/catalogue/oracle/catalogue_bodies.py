"""Guard the original function inventory in a disposable linked catalogue."""
from collections import Counter
import hashlib
import re


def bodies(text):
    # All file-level functions and impl methods at this Rust pin put
    # their closing brace on its own line at the original indentation.
    functions = re.finditer(r"^(    )?(?:pub(?:\(\w+\))? )?fn (\w+)(?:<'a>)?\(", text, re.M)
    for match in functions:
        close = "\n" + (match[1] or "") + "}"
        end = text.index(close, match.end()) + len(close)
        yield match[2], text[match.start():end]


def verify(original, linked):
    expected = list(bodies(original))
    assert len(expected) == 61
    # Forwarding constructors lend a read/compile closure, caller-native
    # paths or the existing snapshot. Every decision is in the callee.
    allowed = {
        "load": "Self::load_with(",
        "load_with": "Self::load_recipes(",
        "publish": "publish_with_compiler(",
        "run_catalogue_tool": "run_catalogue_command(",
        "compile_resident": "compile_resident_in(",
        "with_cargo_home": "ancestor_cargo_dir(",
        "watch": "self.snapshot.borrow_mut().watch(",
    }
    same = [(name, body) for name, body in expected if body in linked]
    assert Counter(name for name, _ in same) == Counter(allowed.keys()), [name for name, _ in same]
    for name, body in same:
        assert allowed[name] in body and linked.count(body) == 1, name
    # Entry::recipe_directory is folded into the K recipe runner.
    retained = Counter(name for name, _ in bodies(linked))
    required = Counter(name for name, _ in expected)
    assert required - retained == Counter(recipe_directory=1)
    assert "recipe_runner::directory(entry)?" in linked
    for marker in ["at_stock_", "at_original_", "AT_SKIP_", "AT_REPLACE_", "AT_RETURN_RUST_"]:
        assert marker not in linked, marker
    for entry in ("at_catalogue_handoff", "at_publish_next", "at_publish_recipe",
                  "at_host_build_next", "at_catalogue_compile", "at_runtime_loader",
                  "at_host_metadata", "at_cargo_row", "at_catalogue_manifest",
                  "at_watch_next", "at_catalogue_read_step", "at_catalogue_key_step"):
        assert re.search(r"::" + entry + r"\(", linked), entry
    return dict(original=len(expected), forwarded=sorted(allowed), folded=["recipe_directory"],
                sha256=hashlib.sha256(linked.encode()).hexdigest())
