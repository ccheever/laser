"""Round trip both sides of each recorded byte tuple through the typed transfer."""
from pathlib import Path

def cases(rows, literal):
    tests=[Path("oracle/wire_tests.lsrk").read_text()]
    for i,row in enumerate(rows):
        if row[0]=="io":
            a,b=map(literal,row[2:])
            tests.append(f"""pub fn test_at_wire_{i}() -> bool:
\tfacets fuel
\treturn at_diagnostics_roundtrip({a}) and at_diagnostics_roundtrip({b})
""")
    return "\n".join(tests)
