from pathlib import Path
src = Path(__file__).resolve().parents[1]
sources = (src/'sources.txt').read_text().splitlines()
parts = [name for name in sources if not name.startswith('vendor/')]
deps = ['vendor/base/fields','vendor/base/text','vendor/plan/types','vendor/plan/reader',
        'vendor/plan/code/layout','vendor/plan/code/decode','types']
def library(body=False):
    paths = [] if body else [src.parent/name for name in deps]
    paths.extend(src/name for name in sources)
    return '\n'.join(path.with_suffix('.lsrk').read_text().expandtabs(2) for path in paths)
if __name__ == '__main__':
    import sys
    print(library('--body' in sys.argv))
