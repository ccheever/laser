#!/usr/bin/env python3
"""Compare kernel-pinned surface printer literals with checked-in source tokens.

Only horizontal whitespace, // comments, blank lines, and the selected #[id("...")]
attribute are discarded. Newline statement boundaries are retained.
All remaining characters must belong to the explicit lexical grammar. No parser,
formatter, frontend binary, IR decompiler, or redundant-parenthesis erasure runs.
"""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(r'[A-Za-z_][A-Za-z_0-9]*|[0-9]+|=>|\.\.|->|<=|>=|==|!=|&&|\|\||<<|>>|\+=|-=|[#(){}\[\],.:+\-*!<>=|]')
BINDINGS = [
    ('letter', 'letterText', 'scan.lsr', 'a3fc2b4958a8'),
    ('digit', 'digitText', 'scan.lsr', '3b963f8c22a5'),
    ('word', 'wordText', 'scan.lsr', 'b0abd71ed059'),
    ('at', 'atText', 'scan.lsr', 'c345409adc67'),
    ('ident_end', 'identEndText', 'scan.lsr', '92c5abe951ec'),
    ('frame', 'frameText', 'scan.lsr', 'a44f499e2732'),
    ('template_end', 'templateEndText', 'scan.lsr', '1fd1690210f2'),
    ('emit', 'emitText', 'lexer.lsr', '96948153ebe9'),
    ('Token', 'tokenDeclText', 'lexer.lsr', '3503ec920536'),
    ('State', 'stateDeclText', 'lexer.lsr', '3a35038c7670'),
    ('hex', 'hexFnText', 'scan.lsr', 'f065771e86ab'),
    ('space', 'spaceFnText', 'scan.lsr', '30d5dc1557a6'),
    ('declaration', 'declarationText', 'scan.lsr', '37632399bc21'),
    ('vendor_end', 'vendorEndText', 'scan.lsr', '163cdea9f898'),
    ('trimmed_end', 'trimmedEndText', 'scan.lsr', '15b122d0aea5'),
    ('punct', 'punctText', 'scan.lsr', '78a74ae6137e'),
    ('threshold_digit', 'thresholdDigitText', 'number.lsr', '8bfb2be56eb8'),
    ('number_overflows', 'numberOverflowsText', 'number.lsr', '0a00023dbd7e'),
    ('scan_line', 'scanLineText', 'lexer.lsr', '0471490ad8e7'),
    ('lex_spans', 'lexSpansText', 'lexer.lsr', '29fdd7acc573'),
    ('Refusal', 'refusalDeclText', 'lexer.lsr', '2efcc59c88f5'),
    ('Level', 'levelDeclText', 'lexer.lsr', '6ed51380518b'),
    ('LexOut', 'lexOutDeclText', 'lexer.lsr', '7245425d956b'),
]


def read_utf8(path):
    # read_text's universal newlines would turn a non-separating lone CR into LF.
    return path.read_bytes().decode('utf-8')


def comment_end(text, pos, hole=False):
    while pos < len(text) and text[pos] not in ('\n' if hole else '\r\n'):
        pos += 1
    return pos


def quoted_end(text, pos, hole=False):
    pos += 1  # opening quote
    while pos < len(text):
        c = text[pos]
        pos += 1
        if c == '"':
            return pos
        if c == '\\':
            if pos == len(text) or (not hole and text[pos] in '\r\n'):
                break
            pos += 1
        elif not hole and c in '\r\n':
            break
    raise ValueError('unterminated quoted literal')


def template_end(text, pos):
    pos += 1  # opening backtick
    while pos < len(text):
        if text[pos] == '`':
            return pos + 1
        if text[pos] == '\\':
            pos += 2
        elif text.startswith('${', pos):
            pos = hole_end(text, pos + 2)
        else:
            pos += 1
    raise ValueError('unterminated template literal')


def hole_end(text, pos):
    depth = 0
    while pos < len(text):
        c = text[pos]
        if c == '}' and depth == 0:
            return pos + 1
        if c == '"':
            pos = quoted_end(text, pos, hole=True)
        elif c == '`':
            pos = template_end(text, pos)
        elif text.startswith('//', pos):
            # Laser's hole scanner stops comments at LF, unlike its outer lexer.
            pos = comment_end(text, pos, hole=True)
        else:
            depth += (c == '{') - (c == '}')
            pos += 1
    raise ValueError('unterminated template hole')


def source_lexemes(text):
    """Opaque literals and comment skipping follow laser-syntax/src/lexer.rs.

    This only locates declarations; tokens() still rejects literals and syntax
    outside the printed terms. Laser has no character literals or block comments:
    reject apostrophe forms and /* rather than inventing lexical hiding rules.
    """
    result = []
    pos = 0
    while pos < len(text):
        start = pos
        c = text[pos]
        if c in ' \t\r\n':
            pos += 1
            continue
        if text.startswith('//', pos):
            pos = comment_end(text, pos)
            continue
        if c == '"' or text.startswith('b"', pos):
            pos = quoted_end(text, pos + (c == 'b'))
        elif c == '`':
            pos = template_end(text, pos)
        elif c == "'" or text.startswith('/*', pos):
            raise ValueError('apostrophe/character or block-comment form outside checker subset')
        else:
            word = re.match(r'[A-Za-z_][A-Za-z_0-9]*|[0-9]+', text[pos:])
            if word:
                pos += word.end()
            elif c in '(){}[],.;:!?@#|&^+-*/%=<>':
                pos += 1
            else:
                raise ValueError(f'unsupported source character at {pos}: {c!r}')
        result.append((text[start:pos], start, pos))
    return result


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
            pos = comment_end(text, pos)
        else:
            match = TOKEN.match(text, pos)
            if not match:
                raise ValueError(f'unsupported lexical byte at {pos}: {text[pos:pos+20]!r}')
            # Laser's number lexer absorbs adjacent letters, digits, `_` and `.`
            # into one literal (`34invariant` is E_BAD_LITERAL): fail closed.
            if match.group()[0].isdigit() and match.end() < len(text) and \
                    (text[match.end()].isalnum() or text[match.end()] in '_.') and \
                    not text.startswith('..', match.end()):
                raise ValueError(f'numeric literal continuation at {pos}: {text[pos:pos+20]!r}')
            result.append(match.group())
            pos = match.end()
    if result and result[-1] == "\n":
        result.pop()
    return result


def definition(text, name, declaration_id):
    # @ref LLP 0002.003#4-sequence-gates-and-cost — lexical source identity independent of the frontend.
    lexemes = source_lexemes(text)
    words = [token for token, _, _ in lexemes]
    depths, closing, stack = [], {}, []
    for i, token in enumerate(words):
        depths.append(len(stack))
        if token in ('(', '[', '{'):
            stack.append(i)
        elif token in (')', ']', '}'):
            if not stack or words[stack[-1]] != {')': '(', ']': '[', '}': '{'}[token]:
                raise ValueError(f'{name}: unbalanced source delimiters')
            closing[stack.pop()] = i
    if stack:
        raise ValueError(f'{name}: unbalanced source delimiters')
    marker = ['#', '[', 'id', '(', f'"{declaration_id}"', ')', ']']
    markers = [i for i in range(len(words)) if depths[i] == 0 and words[i:i+7] == marker]
    if len(markers) != 1:
        raise ValueError(f'{name}: missing/duplicate top-level declaration id')
    marker_start = markers[0]
    # The marker is excluded from the newline-preserving comparison, so its
    # raw text must be exact: Laser rejects `#\n[id(...)]` (fail closed).
    if text[lexemes[marker_start][1]:lexemes[marker_start+6][2]] != f'#[id("{declaration_id}")]':
        raise ValueError(f'{name}: declaration id marker is not written exactly')
    # Current declarations start after a top-level body, or at the file start.
    # This rejects an attribute embedded in an unrelated top-level expression.
    if marker_start and not (words[marker_start-1] == '}' and depths[marker_start-1] == 1):
        raise ValueError(f'{name}: id is not at a top-level declaration boundary')
    start = marker_start + len(marker)
    if name in ('Token', 'State', 'Refusal', 'Level', 'LexOut'):
        prefix = ['#', '[', 'derive', '(', 'Eq', ',', 'Clone', ',', 'Debug', ')', ']']
        if words[start+len(prefix):start+len(prefix)+1] == ['pub']:
            prefix += ['pub']
        prefix += ['value', 'type', name, '=', '{']
    else:
        prefix = (['pub'] if words[start] == 'pub' else []) + ['fn', name, '(']
    if words[start:start+len(prefix)] != prefix or depths[start] != 0:
        raise ValueError(f'{name}: id/name/attributes mismatch')
    # All supported top-level named declarations share the file's name space.
    declarations = [words[i+1] for i, token in enumerate(words[:-1])
                    if depths[i] == 0 and token in ('fn', 'type', 'const', 'enum', 'trait', 'resource')]
    if declarations.count(name) != 1:
        raise ValueError(f'{name}: duplicate top-level declaration name')
    begin = next((i for i in range(start, len(words)) if words[i] == '{' and depths[i] == 0), None)
    if begin is not None and words[begin-1] == '!':
        # The effect row has its own top-level braces before the function body.
        begin = closing[begin] + 1
        if begin >= len(words) or words[begin] != '{' or depths[begin] != 0:
            raise ValueError(f'{name}: effect row is not followed by a body')
    if begin is None:
        raise ValueError(f'{name}: missing declaration body')
    return text[lexemes[start][1]:lexemes[closing[begin]][2]]


DECLARING = ('fn', 'type', 'const', 'enum', 'trait', 'resource', 'object')


def free_names(root, printed_terms):
    """Fail closed on any package declaration that could rebind a printed name.

    Surface evaluation gives prelude names (`Some`, `None`, `List`, ...) fixed
    meaning, but Laser resolves module members before the prelude. So no
    top-level declaration or enum variant in any fragment source file may use an
    identifier that occurs in a printed term, except the checked bindings
    themselves in their own files.
    """
    used = {t for text in printed_terms for t in tokens(text) if t[0].isalpha() or t[0] == '_'}
    bound = {(name, file) for name, _, file, _ in BINDINGS}
    failures = []
    for path in sorted((root / 'showcase/lexer/fragment').glob('*.lsr')):
        words = [w for w, _, _ in source_lexemes(read_utf8(path))]
        depth, enum_depth = 0, None
        for i, word in enumerate(words):
            if word in ('(', '[', '{'):
                depth += 1
            elif word in (')', ']', '}'):
                depth -= 1
                if enum_depth is not None and depth < enum_depth:
                    enum_depth = None
            elif depth == 0 and word in DECLARING and i + 1 < len(words):
                name = words[i+1]
                if word == 'enum':
                    enum_depth = 1
                if name in used and (name, path.name) not in bound:
                    failures.append(f'{path.name}: declaration {word} {name} may rebind a printed name')
            elif enum_depth is not None and depth == enum_depth and word in used:
                failures.append(f'{path.name}: enum variant {word} may rebind a printed name')
    return failures


def check(root):
    term_files = sorted((root / 'validator-s6/S6').glob('SurfaceTerms*.lean'))
    lean = '\n'.join(read_utf8(path) for path in term_files)
    failures = []
    printed_terms = []
    for name, literal, file, declaration_id in BINDINGS:
        matches = re.findall(r'^def ' + literal + r' : String := ("(?:[^"\\]|\\.)*")$', lean, re.M)
        if len(matches) != 1:
            failures.append(f'{name}: expected one string literal')
            continue
        printed = json.loads(matches[0])
        printed_terms.append(printed)
        source = read_utf8(root / 'showcase/lexer/fragment' / file)
        if tokens(printed) != tokens(definition(source, name, declaration_id)):
            failures.append(f'{name}: source/printer token mismatch')
        else:
            print(f'PASS {name} ({len(tokens(printed))} tokens)')
    failures += free_names(root, printed_terms)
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
    expect(tokens('a\r\nb') == tokens('a\nb'))
    expect(tokens('a\rb') == tokens('a b'))
    expect(tokens('a\rb') != tokens('a\nb'))
    expect(tokens('a // ignored\rb') == tokens('a b'))
    expect(tokens('a // ignored\r\nb') == tokens('a\nb'))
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
        files = list((root / 'validator-s6/S6').glob('SurfaceTerms*.lean')) + \
            list((root / 'showcase/lexer/fragment').glob('*.lsr'))
        for path in files:
            file = path.relative_to(root)
            dst = copied / file
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root / file, dst)
        scan = copied / 'showcase/lexer/fragment/scan.lsr'
        original = read_utf8(scan)
        mutations = [
            ('inout toks: List<Token>, at: size', 'toks: List<Token>, at: size'),
            ('let mut frames: size = 1', 'let frames: size = 1'),
            ('let mut frames: size = 1', 'let mut frames: u32 = 1'),
            ('frame(toks, scratch, 0)', 'frame(toks, scratch, 1)'),
            ('frame(toks, scratch + frames, 1)', 'frame(toks, scratch - frames, 1)'),
            ('continue\n', 'break\n'),
            ('frames -= 1', 'frames += 1'),
            ('return Some(i + 1)', 'Some(i + 1)'),
            ('return Some(i + 1)', 'return Some(i + 2)'),
            ('return None', 'return Some(i)'),
            ('} else if c == 36', '}\nif c == 36'),
            ('b[i] != 34', 'b[i] == 34'),
            ('i += if b[i] == 92', 'i += if b[i] == 93'),
            ('toks[scratch + frames - 1].start = depth + 1',
             'toks[scratch + frames - 1].end = depth + 1'),
            ('c >= 65', 'c >= 66'),
            ('let mut i = start\n  while', 'let mut i = start while'),
            ('let mut i = start\n  while', 'let mut i = start\r  while'),
            ('i < limit && (word', 'i <= limit && (word'),
            ('92c5abe951ec', '92c5abe951ed'),
            ('#[id("92c5abe951ec")]', '#\n[id("92c5abe951ec")]'),
            ('b[i] != 34', 'b[i] != 34invariant'),
            ('return Some(i + 1)', 'return Some(i + 1_0)'),
        ]
        for old, new in mutations:
            scan.write_bytes(original.replace(old, new, 1).encode('utf-8'))
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    check(copied)
            except (SystemExit, ValueError):
                cases += 1
            else:
                raise AssertionError(f'accepted mutation {old!r}')

        marker = '#[id("92c5abe951ec")]'
        payload = marker + '\n' + definition(original, 'ident_end', '92c5abe951ec')
        changed = original.replace(marker, '#[id("changed")]').replace('i += 1', 'i += 2', 1)
        attacks = [
            # The review's exact attack: changed live code/ID, original in a template.
            changed + '\ntest "template decoy" {\n  let text = `' + payload + '`\n}\n',
            changed + '\n' + '\n'.join('// ' + line for line in payload.split('\n')),
            changed + '\ntest "string decoy" {\n  let text = ' + json.dumps(payload) + '\n}\n',
            changed + '\ntest "bytes decoy" {\n  let text = b' + json.dumps(payload) + '\n}\n',
            changed + '\ntest "nested decoy" {\n' + payload + '\n}\n',
            changed + '\n' + marker + '\ntest "unattached id" {}\n' + payload[len(marker):],
            original + '\nfn ident_end() {\n  0\n}\n',
            original + '\nvalue type ident_end = {\n  field: size,\n}\n',
            changed + '\n/*\n' + payload + '\n*/\n',
            changed + "\ntest \"character decoy\" {\n  let c = '{'\n" + payload + '\n}\n',
            # Review attack: module members resolve before the prelude.
            original + '\nfn Some(x: size) -> Option<size> {\n  None\n}\n',
            original + '\nenum Shadow {\n  None,\n}\n',
            original + '\nfn letter(c: u8) -> bool {\n  true\n}\n',
        ]
        for index, attack in enumerate(attacks, 1):
            scan.write_bytes(attack.encode('utf-8'))
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    check(copied)
            except (SystemExit, ValueError):
                cases += 1
            else:
                raise AssertionError(f'accepted declaration-selection attack {index}')
        harmless = [
            original.replace('\n', '\r\n'),
            original + '\ntest "template text" {\n  let text = `' + payload + '`\n}\n',
            original + '\n' + '\n'.join('// ' + line for line in payload.split('\n')),
            original + '\ntest "quoted text" {\n  let text = ' + json.dumps(payload) +
            '\n  let bytes = b"{ }"\n}\n',
            original + '\ntest "nested templates" {\n  let text = `\\` ${"}"} ${`nested ${0}`} '
            '${0 // } ignored\n} '+ payload + '`\n}\n',
        ]
        for source in harmless:
            scan.write_bytes(source.encode('utf-8'))
            with contextlib.redirect_stdout(io.StringIO()):
                check(copied)
            cases += 1
        lexer = copied / 'showcase/lexer/fragment/lexer.lsr'
        lexer_original = read_utf8(lexer)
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
        # Every newly admitted construct is bound, including public/effect
        # signatures and each added declaration. Exercise actual full checks.
        lexer.write_text(lexer_original)
        scan.write_text(original)
        construct_mutations = {
            'scan.lsr': [
                ('!letter', 'letter'),
                ('end > begin', 'end >= begin'),
                ('40 => 23,', '40 => 24,'),
                ('_ => 0,', '_ => 1,'),
                ('digit(c) || c >= 65', 'digit(c) && c >= 65'),
            ],
            'number.lsr': [
                ('pub fn number_overflows', 'fn number_overflows'),
                (' ! {trap}', ''),
                ('integer_digits: i64', 'integer_digits: i53'),
                ('comparison = -1', 'comparison = 1'),
                ('exponent * 10', 'exponent + 10'),
                ('as i64', 'as i53'),
                ('exponent = -exponent', 'exponent = exponent'),
                ('308 => 50,', '308 => 51,'),
            ],
            'lexer.lsr': [
                ('inout bad_col: u32', 'bad_col: u32'),
                ('inout s: State', 's: State'),
                ('template.is_none()', 'template.unwrap()'),
                ('i = template.unwrap()', 'i = template'),
                ('if !closed', 'if closed'),
                ('punct(c, if i + 1 < end', 'punct(c, if i < end'),
                ('begin - s.base + 1, s)', 'begin - s.base + 1, bad_col)'),
                ('assert n <= 16777214', 'assert n < 16777214'),
                ('n * 2 + 1', 'n * 3 + 1'),
                ('let mut s = State {ntok: 0', 'let mut s = State {ntok: 1'),
                ('let last = toks[s.ntok - 1]', 'let last = toks[s.ntok]'),
                ('last.col_kind >> 8', 'last.col_kind << 8'),
                ('for j in 0..count', 'for j in 1..count'),
                ('levels[0].attributes = true', 'levels[0].attributes = false'),
                ('saved[j].indent = levels[j].indent', 'saved[j].indent = levels[j].attributes'),
                ('}, nref: s.nref, consumed}', '}, nref: s.nref, consumed: n}'),
                ('id: u32,', 'id: size,'),
                ('attributes: bool,', 'attributes: u8,'),
                ('consumed: size,', 'consumed: u32,'),
                (' ! {trap}', ' ! {}'),
            ],
        }
        for filename, mutations in construct_mutations.items():
            path = copied / 'showcase/lexer/fragment' / filename
            baseline = read_utf8(root / 'showcase/lexer/fragment' / filename)
            for old, new in mutations:
                if old not in baseline:
                    raise AssertionError(f'missing construct mutation target {old!r}')
                path.write_bytes(baseline.replace(old, new, 1).encode('utf-8'))
                try:
                    with contextlib.redirect_stdout(io.StringIO()):
                        check(copied)
                except (SystemExit, ValueError):
                    cases += 1
                else:
                    raise AssertionError(f'accepted construct mutation {old!r}')
            path.write_bytes(baseline.encode('utf-8'))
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
