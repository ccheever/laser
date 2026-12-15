"""Private reader leaves, using their unchanged source and generated scene table."""
from pathlib import Path


def source(rust,scene):
    tables=(rust/'engine/core-plan/src/native_tables.rs').read_text()
    content=scene.read_text()
    helpers=content[content.index('pub fn field_content('):content.index('pub fn field_keyboard(')]
    lookup=tables[tables.index('#[derive(Default)]\npub struct CommandTargets'):tables.index('#[cfg(exact_native)]\nmod rows')]
    autocomplete=tables[tables.index('    fn autocomplete('):tables.index('    pub(super) fn viewport(')]
    return ('mod exact_scene {\n'+helpers+'}\n'+lookup+autocomplete+
            Path('oracle/readers.rs').read_text())
