"""Install the same observer adapter in the benchmark and the Rust overlay."""
from pathlib import Path

here=Path(__file__).parent


def adapter(s):
    start = s.index('/// A chunk is usually')
    end = s.index('impl Band {')
    fixtures = s[start:end].replace('#[derive(Default)]', '#[cfg(all(test, debug_assertions))]\n#[derive(Default)]')
    s = s[:start]+fixtures+(here/'directory.rs').read_text()+'\n'+s[s.index('#[cfg(all(test, debug_assertions))]',end):]
    s=s.replace('chunks: Vec<ChunkBox>,','chunks: SpatialDirectory,')
    s=s[:s.index('    pub(crate) fn clean(')]+(here/'observer.rs').read_text()+s[s.index('    #[inline]'):]
    s=s.replace('        let visible = |band: &Band| band.bounds.is_none_or(|b| !planes.outside(b));','')
    s=s.replace('let chunk = &self.chunks[','let chunk = &self.chunks.0[')
    s=s.replace('debug_assert!(!chunk.dirty);','debug_assert_eq!(chunk.head.dirty, 0);')
    s=s.replace('chunk.rest.last().map_or(offset, |band| band.end - 1)',
                'chunk.bands.get(1..).and_then(|tail| tail.last()).map_or(offset, |band| band.end - 1)')
    s=s[:s.index('            let ends_before')]+(here/'filter.rs').read_text()+s[s.index('        }\n        spans.clear()'):]
    return s
