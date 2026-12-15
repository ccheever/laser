"""Extract whole K declarations used by a single mutation replay."""
import re

# This is only for the lead's flat build. Fall back to the whole source
# for unknown forms such as owner methods. Keep declaration order.
decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)')
other = re.compile(r'(?m)^(?!@export_abi$|(?:pub )?(?:fn|record|const|sum) |//)\S')
skip = re.compile(r'b?"(?:\\.|[^"\\])*"|//[^\n]*')
word = re.compile(r'\b[A-Za-z_]\w*\b')


def identifiers(text):
    return set(word.findall(skip.sub('',text)))


def focus(body, original, tests):
    if other.search(body) or body.count(original)!=1:
        return body
    before, after = body.split(original)
    sections = []
    declarations = {}
    for part in (before,after):
        matches = list(decl.finditer(part))
        spans = {}
        for i,match in enumerate(matches):
            end = matches[i+1].start() if i+1<len(matches) else len(part)
            spans[match[1]] = part[match.start():end]
        sections.append(spans)
        declarations.update(spans)
    # Keep the *whole* implementation under test, even its private helpers.
    required = identifiers(original+tests)
    todo = list(required)
    while todo:
        name = todo.pop()
        if name in declarations:
            found = identifiers(declarations[name])-required
            todo.extend(found)
            required.update(found)
    return original.join(''.join(src for key,src in part.items() if key in required)
                         for part in sections)
