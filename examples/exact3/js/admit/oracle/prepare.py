"""Use the original packages by path, with their locked dependencies only."""
import json
import os
from pathlib import Path
import shutil

tree = Path(os.environ['RUST_TREE'])
project = Path(os.environ['TMPDIR']) / 'project'
project.mkdir()
manifest = f'''[workspace]
resolver = "2"

[package]
name = "js-admit-oracle"
version = "0.0.0"
edition = "2021"

[lib]
path = "empty.rs"

[dependencies]
exact-js-admit = {{ path = {json.dumps(str(tree/'js/admit'))} }}
exact-js-api = {{ path = {json.dumps(str(tree/'js/api'))} }}

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
'''
(project / 'empty.rs').touch()
(project / 'Cargo.toml').write_text(manifest)
shutil.copyfile('oracle/Cargo.lock', project / 'Cargo.lock')
