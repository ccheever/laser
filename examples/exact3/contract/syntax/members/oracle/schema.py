"""Read the reference type surface for oracle fixtures and ABI conversions only."""
from pathlib import Path
import os, re

base = Path(os.environ["RUST_TREE"])/"contract/syntax/src"
types = {
    "anatomy": (13, "Anatomy PartDecl Mark"),
    "members": (132, "MembersLine Splice Members Deferred"),
    "midi": (136, "MidiStep"),
    "params": (141, "Params ComponentParam ParamAttr ParamValue"),
    "sequence": (156, "Sequence"),
    "tap": (157, "TapForm"),
    "test_steps": (158, "StateComparison FetchFailure CallFailure TestDecl LayoutOperand Step"),
    "tool": (164, "Consequence Tool")
}

def fields(body):
    return re.findall(r'(\w+): (.*?),\s*$',body,re.M)

def definitions():
    for module, (start, names) in types.items():
        text = re.sub(r'//.*', '', (base/(module+".rs")).read_text())
        for id_, name in enumerate(names.split(), start):
            if name in ("FetchFailure","CallFailure"):
                line = re.search(r'failure_words!\('+name+r' \{(.*)\}',text)[1]
                variants = [(v, "unit", []) for v in re.findall(r'(\w+) =>',line)]
            else:
                kind,body = re.search(r'^pub (struct|enum) '+name+r' \{(.*?)\n\}',text,re.S|re.M).groups()
                if kind == "struct":
                    variants = [("", "struct", fields(body))]
                else:
                    variants = []
                    for variant, group, arg in re.findall(r'^    (\w+)(?: \{(.*?)\n    \}|\((.*?)\))?,',body,re.M|re.S):
                        if arg:
                            variants.append((variant,"tuple",[("item",arg)]))
                        else:
                            variants.append((variant,"struct" if group else "unit",fields(group)))
            assert variants, name
            yield id_,name,variants

if __name__ == "__main__":
    for id_, name, variants in definitions():
        print(id_,name,len(variants),[len(fs) for v,kind,fs in variants])
