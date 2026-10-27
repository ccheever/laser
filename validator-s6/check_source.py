#!/usr/bin/env python3
"""Compare kernel-pinned surface printer literals with checked-in source tokens.

Only horizontal whitespace, // comments, blank lines, and standalone #[id("...")]
lines are discarded. Newline statement boundaries are retained.
All remaining characters must belong to the explicit lexical grammar. No parser,
formatter, frontend binary, IR decompiler, or redundant-parenthesis erasure runs.
"""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(r'[A-Za-z_][A-Za-z_0-9]*|[0-9]+|->|<=|>=|==|!=|&&|\|\||<<|>>|\+=|[#(){}\[\],.:+\-<>=|]')
BINDINGS = [
    ('letter', 'letterText', 'scan.lsr', 'a3fc2b4958a8'),
    ('digit', 'digitText', 'scan.lsr', '3b963f8c22a5'),
    ('word', 'wordText', 'scan.lsr', 'b0abd71ed059'),
    ('at', 'atText', 'scan.lsr', 'c345409adc67'),
    ('ident_end', 'identEndText', 'scan.lsr', '92c5abe951ec'),
    ('emit', 'emitText', 'lexer.lsr', '96948153ebe9'),
    ('Token', 'tokenDeclText', 'lexer.lsr', '3503ec920536'),
    ('State', 'stateDeclText', 'lexer.lsr', '3a35038c7670'),
]


def tokens(text):
    result = []
    pos = 0
    while pos < len(text):
        if text[pos] in ' \t\r':
            pos += 1
        elif text[pos] == '\n':
            if result and result[-1] != '\n':
                result.append('\n')
            pos += 1
        elif text.startswith('//', pos):
            end = text.find('\n', pos)
            pos = len(text) if end < 0 else end
        else:
            match = TOKEN.match(text, pos)
            if not match:
                raise ValueError(f'unsupported lexical byte at {pos}: {text[pos:pos+20]!r}')
            result.append(match.group())
            pos = match.end()
    if result and result[-1] == "\n":
        result.pop()
    return result


def definition(text, name, declaration_id):
    marker = f'#[id("{declaration_id}")]'
    # Pin the declaration identity, then extract balanced braces independently.
    if text.count(marker) != 1:
        raise ValueError(f'{name}: missing/duplicate declaration id')
    start = text.index(marker) + len(marker)
    rest = text[start:].lstrip(" \t\r\n")
    if name in ('Token', 'State'):
        header = rest[:rest.index('{')]
        if not re.fullmatch(r'#\[derive\(Eq, Clone, Debug\)\]\s+(?:pub )?value type ' + name + r' = ', header):
            raise ValueError(f'{name}: record id/name/attributes mismatch')
    elif not rest.startswith(f'fn {name}('):
        raise ValueError(f'{name}: id/name mismatch')
    begin = rest.index('{')
    depth = 1
    end = begin + 1
    while depth:
        if end >= len(rest):
            raise ValueError(f'{name}: unbalanced definition')
        if rest.startswith('//', end):
            newline = rest.find('\n', end)
            if newline < 0:
                raise ValueError('unterminated definition')
            end = newline
            continue
        depth += (rest[end] == '{') - (rest[end] == '}')
        end += 1
    return rest[:end]


def check(root):
    lean = (root / 'validator-s6/S6/SurfaceTerms.lean').read_text()
    failures = []
    for name, literal, file, declaration_id in BINDINGS:
        matches = re.findall(r'^def ' + literal + r' : String := ("(?:[^"\\]|\\.)*")$', lean, re.M)
        if len(matches) != 1:
            failures.append(f'{name}: expected one string literal')
            continue
        printed = json.loads(matches[0])
        source = (root / 'showcase/lexer/fragment' / file).read_text()
        if tokens(printed) != tokens(definition(source, name, declaration_id)):
            failures.append(f'{name}: source/printer token mismatch')
        else:
            print(f'PASS {name} ({len(tokens(printed))} tokens)')
    if failures:
        raise SystemExit('\n'.join(failures))
    print(f'{len(BINDINGS)}/{len(BINDINGS)} source round trips passed')


def self_test(root):
    import contextlib
    import io
    import shutil
    import tempfile

    cases = 0

    def expect(condition):
        nonlocal cases
        if not condition:
            raise AssertionError(f'normalization regression {cases + 1}')
        cases += 1

    expect(tokens('a + b') == tokens('a\t+  b'))
    expect(tokens('a\n\n// comment\nb') == tokens('a\nb'))
    expect(tokens('a // ignored { }\nb') == tokens('a\nb'))
    expect(tokens('a\nb') != tokens('a b'))
    expect(tokens('a <= b') != tokens('a < b'))
    expect(tokens('(a || b) && c') != tokens('a || b && c'))
    expect(tokens('a b') != tokens('ab'))
    try:
        tokens('a\u00a0b')
    except ValueError:
        cases += 1
    else:
        raise AssertionError('non-ASCII whitespace accepted')

    # Run the actual checker against isolated copies. Never edit checked-in
    # evidence, and do not exercise a Rust parser or formatter even in tests.
    with tempfile.TemporaryDirectory(prefix='s6-source-') as tmp:
        copied = Path(tmp)
        for file in ['validator-s6/S6/SurfaceTerms.lean',
                     'showcase/lexer/fragment/scan.lsr',
                     'showcase/lexer/fragment/lexer.lsr']:
            dst = copied / file
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root / file, dst)
        scan = copied / 'showcase/lexer/fragment/scan.lsr'
        original = scan.read_text()
        mutations = [
            ('c >= 65', 'c >= 66'),
            ('let mut i = start\n  while', 'let mut i = start while'),
            ('i < limit && (word', 'i <= limit && (word'),
            ('92c5abe951ec', '92c5abe951ed'),
        ]
        for old, new in mutations:
            scan.write_text(original.replace(old, new, 1))
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    check(copied)
            except (SystemExit, ValueError):
                cases += 1
            else:
                raise AssertionError(f'accepted mutation {old!r}')
        lexer = copied / 'showcase/lexer/fragment/lexer.lsr'
        lexer_original = lexer.read_text()
        for old, new in [('value type State = {\n  ntok: size,', 'value type State = {\n  ntok: u32,'),
                         ('col_kind: u32,', 'packed: u32,')]:
            scan.write_text(original)
            lexer.write_text(lexer_original.replace(old, new, 1))
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    check(copied)
            except (SystemExit, ValueError):
                cases += 1
            else:
                raise AssertionError(f'accepted schema mutation {old!r}')
        lexer.write_text(lexer_original)
        scan.write_text(original.replace('i += 1', 'i  +=  1 // harmless comment', 1))
        with contextlib.redirect_stdout(io.StringIO()):
            check(copied)
        cases += 1
    print(f'{cases}/{cases} normalization and mutation regressions passed')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=ROOT)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    check(args.root)
    if args.self_test:
        self_test(args.root)
