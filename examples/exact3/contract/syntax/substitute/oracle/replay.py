from pathlib import Path
here=Path(__file__).resolve().parent
def tests():
    out=[(here/"replay.lsrk").read_text(),(here/"limits.lsrk").read_text()]
    for i,line in enumerate((here/"vectors.txt").read_text().splitlines()):
        data="".join(f"\\x{x:02x}" for x in bytes.fromhex(line))
        out.append(f'pub fn test_cs_su_vector_{i}() -> bool:\n  return cs_su_replay(b"{data}")\n')
    return "\n".join(out)
if __name__=="__main__":
    print(tests())
