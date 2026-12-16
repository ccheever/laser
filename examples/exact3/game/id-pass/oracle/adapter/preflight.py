"""Check generated Rust consumers before compiling the overlay.

The adapters use distinct record types. Splicing a stock method into the
overlay may not typecheck, so reject the fallback at source construction,
independently of typechecking and the runtime fault probes.
"""
from collections import defaultdict
from hashlib import sha256
import json
from pathlib import Path
import re

def bodies(source):
    # Only the pinned Rust files and their generated counterparts are inputs.
    # Ignore braces in strings, comments and single-character literals.
    code=re.sub(r'//[^\n]*|"(?:\\.|[^"\\])*"|\x27[{}]\x27',lambda m:' '*len(m[0]),source)
    found=defaultdict(list)
    for match in re.finditer(r'\bfn\s+(\w+)\s*[^;{}]*\{',code):
        level=1
        i=match.end()
        while level:
            level+=(code[i]=='{')-(code[i]=='}')
            i+=1
        found[match[1]].append(source[match.end():i-1].strip())
    return found

def inventory(base,target):
    for folder in ['src','examples']:
        for src in sorted((base/folder).rglob('*.rs')):
            rel=src.relative_to(base)
            stock=src.read_text()
            actual=(target/rel).read_text()
            if actual==stock: continue
            old=bodies(stock)
            entries={}
            for name,group in bodies(actual).items():
                if len(old[name])!=len(group): continue
                for n,(original,patched) in enumerate(zip(old[name],group)):
                    if original and original!=patched:
                        entries[name+('#'+str(n) if len(group)>1 else '')]=(original,patched)
            yield str(rel),sha256(actual.encode()).hexdigest(),entries

def check_fallbacks(base,target):
    expected=json.loads(Path('oracle/adapter/consumers.json').read_text())
    results={}
    for path,digest,entries in inventory(base,target):
        assert digest==expected[path],(path,'unreviewed adapter source')
        # Test both forms against the same guard as the live generated body.
        # A discarded call still leaves the normal K trace in the second form.
        for entry,(stock,patched) in entries.items():
            # Construct the two alternative module inputs. The caller may
            # have an identical block in more than one method, so find the
            # selected occurrence inside its own function.
            name=entry.split('#')[0]
            source=(target/path).read_text()
            signatures=list(re.finditer(r'\bfn\s+'+name+r'\s*[^;{}]*\{',source))
            start=signatures[int(entry.partition('#')[2] or 0)].end()
            start=source.index(patched,start)
            def build(body):
                variant=source[:start]+body+source[start+len(patched):]
                return sha256(variant.encode()).hexdigest()==expected[path]
            assert build(patched)
            assert not build(stock),(path,entry,'returned stock answer')
            assert not build('let _ = (|| {\n'+patched+'\n})();\n'+stock),(path,entry,'discarded K result')
        results[path]=sorted(entries)
    assert set(results)==set(expected)
    count=sum(map(len,results.values()))
    assert count
    return dict(entries=count,stock_refused=count,discard_refused=count,methods=results)
