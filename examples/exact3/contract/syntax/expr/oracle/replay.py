from pathlib import Path
def literal(word):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(word))+'"'
lines=Path('vectors.txt').read_text().splitlines()
with open('cases.lsrk','w') as f:
    for i,line in enumerate(dict.fromkeys(lines)):
        a,b,c=map(literal,line.split(' '))
        print(f'pub fn test_cs_ex_look_{i}() -> bool:\n  return cs_ex_replay(words: {a}, text: {b}, answers: {c})',file=f)
with open('cases.lsrk','a') as f:
    for i,line in enumerate(Path('grammar.out').read_text().splitlines()):
        src,answer=map(literal,line.split(' '))
        print(f'pub fn test_cs_ex_ast_{i+1}() -> u32:\n  return cs_ex_case(src: {src}, expected: {answer})',file=f)
with open('cases.lsrk','a') as f:
    for i,line in enumerate(Path('surface.out').read_text().splitlines()):
        src,answer=map(literal,line.split(' '))
        print(f'pub fn test_cs_ex_surface_{i+1}() -> u32:\n  return cs_ex_surface(src: {src}, expected: {answer})',file=f)
