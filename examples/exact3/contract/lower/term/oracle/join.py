from pathlib import Path
src = Path(__file__).resolve().parents[1]
sources = (src/'sources.txt').read_text().splitlines()
parts = [name for name in sources if not name.startswith('vendor/')]
deps = ['vendor/base/fields','vendor/base/text','vendor/plan/types','vendor/plan/reader',
        'vendor/plan/code/layout','vendor/plan/code/decode','types',
        'shared/messages','shared/term_emit']
def joined(path):
    text = path.with_suffix('.lsrk').read_text().expandtabs(2)
    if path.parent != src.parent/'shared':
        return text
    # The lead's modules import their siblings, which this flat join
    # already holds. Their helpers stay private so the native ABI and
    # Wasm exports only name term's entries.
    body = ''.join(line for line in text.splitlines(True) if not line.startswith('from '))
    return body.replace('pub fn cl_', 'fn cl_')
def library(body=False):
    paths = [] if body else [src.parent/name for name in deps]
    paths.extend(src/name for name in sources)
    return '\n'.join(joined(path) for path in paths)
if __name__ == '__main__':
    import sys
    print(library('--body' in sys.argv))
