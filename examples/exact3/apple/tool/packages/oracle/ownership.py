"""Borrow production expressions verbatim from the pinned source.

Keep the Rust selection loops intact. The compiler and filesystem in
the recorder return their arguments so the oracle can observe ordering.
"""
from pathlib import Path
import os

def block(source,head,stop):
    start=source.index(head)
    return source[start:source.index(stop,start)]

def generate(work):
    tree=Path(os.environ["RUST_TREE"])
    source=tree/'apple/tool/src/build/native_views'
    local=(source/'local.rs').read_text()
    codegen=(tree/'modules/schema/src/codegen.rs').read_text()
    body=Path("oracle/ownership.rs").read_text()
    for token,original in [
        ('PASCAL',block(codegen,'pub fn pascal_slug','fn snake_slug')),
        ('CLAIM',block(local,'        let stem = codegen::pascal_slug','        let schema = local::load')),
        ('PROVIDER',block(local,'struct Provider {','pub fn has_calls')),
        ('PATHS',block(local,'                    sources.extend(paths.iter()', '\n')),
        ('PUBLISH',block(local,'        result.providers.push(Provider {','\n    }')),
        ('COMPILE',block(local,'            for provider in &self.providers {\n                let name','            args.extend(libs)')),
    ]:
        assert token in body
        body=body.replace(token,original)
    (work/'ownership.rs').write_text(body)
