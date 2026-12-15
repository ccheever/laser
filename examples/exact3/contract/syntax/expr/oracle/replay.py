from pathlib import Path
def literal(word):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(word))+'"'
lines=Path('vectors.txt').read_text().splitlines()
with open('cases.lsrk','w') as f:
    for i,line in enumerate(dict.fromkeys(lines)):
        a,b,c=map(literal,line.split(' '))
        print(f'pub fn test_cs_ex_look_{i}() -> bool:\n  return cs_ex_replay(words: {a}, text: {b}, answers: {c})',file=f)
