"""Compile the two authored pictures and the asset agreement and refusal cases."""
from pathlib import Path
import os
import textwrap

s = (Path(os.environ["RUST_TREE"])/"game/core/tests/look_bake.rs").read_text()
pictures = s[s.index('use exact_game_core'):s.index('#[test]')]
assets = s[s.index('struct Finalized;'):s.index('#[test]', s.index('struct Finalized;'))]
missing = s[s.index('    struct MissingAsset;'):s.index('    let error = Sim::new::<MissingAsset>')]
Path('bake_def.rs').write_text(pictures + assets + textwrap.dedent(missing))
