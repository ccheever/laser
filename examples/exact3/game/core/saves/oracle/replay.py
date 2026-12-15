from pathlib import Path


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def headers():
    for i, line in enumerate(Path('heads.tsv').read_text().splitlines()):
        raw, expected = line.split('\t')
        print(f'pub fn test_gc_saves_head_{i}() -> bool:')
        print(f'\tlet h=gc_saves_head({literal(bytes.fromhex(raw))})')
        fields = ['code', 'version', 'logic', 'content', 'at']
        print('\treturn ' + ' and '.join(f'h.{k}=={v}' for k, v in zip(fields, expected.split(), strict=True)))


if __name__ == '__main__':
    headers()
