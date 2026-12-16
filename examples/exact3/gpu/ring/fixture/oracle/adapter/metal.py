"""Build only the independent validation tests. Keep every selected test byte-for-byte."""
from pathlib import Path
import shutil

def isolate(workspace):
    metal=workspace/"metal"
    (metal/"build.rs").unlink()
    lib=metal/"src/lib.rs"
    original=lib.read_text()
    lib.write_text(Path("oracle/adapter/validation.rs").read_text()+original[original.index("pub fn target()"):])
    validator=metal/"src/validate.rs"
    body=validator.read_text()
    # The invalidation module needs a live MetalDevice and the compiled kernel.
    a=body.index('#[path = "invalidation_tests.rs"]')
    b=body.index('#[path = "serves_tests.rs"]')
    validator.write_text(body[:a]+body[b:])
