import json
from pathlib import Path


def lit(s):
    return 'b"'+''.join('\\x%02x' % c for c in s.encode())+'"'


def replay():
    cases=[]
    for i,(s,lookup,provenance) in enumerate(json.loads(Path("oracle/positions.json").read_text())):
        case=f"pub fn test_ses_inspect_place_{i}() -> bool:\n"
        for fn,p in (("lookup",lookup),("provenance",provenance)):
            case+=f"\tlet {fn}=ses_{fn}({lit(s)})\n"
            case+="\tif "+" or ".join(f"{fn}.{k}!={v}" for k,v in zip(("kind","file","line","col"),p))+": return false\n"
        cases.append(case+"\treturn true\n")
    return "\n".join(cases)
