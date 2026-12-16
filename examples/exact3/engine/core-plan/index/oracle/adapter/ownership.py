"""Fail closed at assembly if a reviewed bridge body was replaced.

Value tests alone cannot tell two equal answers apart. Check the actual
published projection before compiling, including the private helpers.
These are source controls, separate from executable early returns.
"""
from hashlib import sha256
from pathlib import Path
import re

from adapter.overlay import MODULE

ENTRY = re.compile(r'(?m)^    (?:pub(?:\((?:crate|super)\))? fn |fn (?=fmt\(|drop\())(\w+)\([^{}]*\)\s*(?:->\s*([^{}]*?))?\s*\{')
AUDIT = Path('index/oracle/adapter/bridge.sha256')


def entries(source):
    # The pinned Rust uses a closing brace on a line of its own, at
    # the indentation of the signature. No parsing of Rust expressions.
    result = {}
    for match in ENTRY.finditer(source):
        name = match[1]
        if name in result:
            name = 'preview_' + name
        assert name not in result
        result[name] = (match.end(), source.index('\n    }', match.end()))
    return result


def approve(source):
    if sha256(source.encode()).hexdigest() != AUDIT.read_text().strip():
        raise ValueError('unreviewed bridge projection, inspect the assembled adapter')


def substitutions(source, rust):
    approve(source)
    refs = {}
    for file in ('geometry.rs', 'sum_tree.rs', 'work.rs'):
        stock = (rust/MODULE.parent/file).read_text()
        if file == 'work.rs':
            stock = '\n'.join('    '+line for line in stock.splitlines())
        for name, (a,b) in entries(stock).items():
            if file == 'sum_tree.rs' and name == 'total_height':
                name = 'preview_total_height'
            refs[name] = stock[a:b]
    # The reference preview has implicit field destruction, no Drop body.
    refs['drop'] = '()'
    refs['record'] = refs['count']
    refused = []
    for name, (start,end) in entries(source).items():
        # Preserve the call, then replace the final expression. This is
        # the assembly gate, before Rust resolves the two private layouts.
        substituted = (source[:start] + '\n        let _ = (|| {' + source[start:end]
                       + '\n        })();\n' + refs[name] + source[end:])
        try:
            approve(substituted)
        except ValueError:
            refused.append(name)
        else:
            raise AssertionError(name)
    return refused
