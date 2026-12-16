"""Find authored colors in test literals, including stops embedded in gradients."""
from pathlib import Path
import re

start = re.compile(r"(?<![\w-])(?:light-dark|rgba?|hsla?|hwb|(?:ok)?l(?:ab|ch)|color)\(",re.I)
named = re.compile(r"(?<![\w-])(?:red|blue|black|green|white|orange|transparent|currentcolor)(?![\w-])",re.I)
hexcolor = re.compile(r"#[0-9a-fA-F]{3,8}\b")

def literals(tree):
    for path in sorted((tree/"kernel/style").rglob("*.rs")):
        source=path.read_text()
        if path.parent.name!="tests" and not path.stem.endswith("tests"):
            sections=re.split(r"(?m)^\s*#\[(?:cfg\(test\)|test)\]",source,maxsplit=1)
            if len(sections)==1:
                continue
            source=sections[1]
        for match in re.finditer(r'"([^"\\\n]*)"',source):
            text=match[1]
            for pat in (named,hexcolor):
                for color in pat.finditer(text):
                    yield color[0]
            for opening in start.finditer(text):
                depth=1
                for end in range(opening.end(),len(text)):
                    depth+=(text[end]=="(")-(text[end]==")")
                    if depth==0:
                        yield text[opening.start():end+1]
                        break

def harvested(tree):
    return sorted(set(literals(tree)))
