"""Use the original Rows implementation with a test-only erased slot provider."""
from pathlib import Path
import os

src = Path(os.environ['RUST_TREE'])/'game/core/src'
looks = (src/'looks.rs').read_text()
publish = (src/'publish.rs').read_text()
Path('projection_trait.rs').write_text('use crate::Looks; use std::any::Any;\n' +
    looks[looks.index('pub(crate) trait Projection'):looks.index('pub(crate) struct Projected')])
Path('projection_rows.rs').write_text(
    publish[publish.index('pub struct Publication<T>'):publish.index('crate::components!')] +
    publish[publish.index('#[derive(Clone)]\npub struct PublicationChange'):publish.index('mod limit_tests')].rsplit('#[cfg', 1)[0])
