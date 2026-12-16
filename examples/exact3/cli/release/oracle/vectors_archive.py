import json
from replay import lit


def replay(oracle):
    tests = [(oracle / 'archive_vectors.lsrk').read_text()]
    seen = set()
    for _, _, _, traces, *_ in map(json.loads, (oracle / 'symbols.jsonl').read_text().splitlines()):
        for fields in traces:
            table = fields[0][4]
            keys, places = map(bytes, fields[9:11])
            while keys:
                read = lambda b: int.from_bytes(b[:4], 'little')
                key_len = 4 + (read(keys) if table == 2 else 0)
                key, keys = keys[:key_len], keys[key_len:]
                end = 4 + read(places)
                length = end + 16 + read(places[end+12:])
                row, places = places[:length], places[length:]
                if (table, key, row) in seen:
                    continue
                seen.add((table, key, row))
                args = (f'table: {table},id: {read(key)},name: {lit(key[4:] if table == 2 else b"unused")},file: {lit(row[4:end])},'
                        f'line: {read(row[end:])},column: {read(row[end+4:])},'
                        f'present: {str(bool(read(row[end+8:]))).lower()},symbol: {lit(row[end+16:])},'
                        f'key: {lit(key)},row: {lit(row)}')
                tests.append(f'pub fn test_xcli_archive_{len(seen)}() -> bool:\n\tfacets fuel\n\treturn xcli_archive_check({args})')
            assert not places
    assert {x[0] for x in seen} == {1, 2, 3, 4}
    return '\n'.join(tests) + '\n'
