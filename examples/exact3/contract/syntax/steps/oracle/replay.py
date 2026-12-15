from pathlib import Path
cases=[]
def lit(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'
for line in Path('launch.txt').read_text().splitlines():
    tag,x,m,has,want,bits=line.split(' ')
    cases.append((tag,lit(x),lit(m),has,want,bits))
for i,(a,x,xm,xhas,want,bits) in enumerate(cases):
    print(f'pub fn test_cs_launch_{i}() -> bool:')
    print(f'  if cs_is_launch({a})!={want}: return false')
    for j,(b,y,ym,yhas,_,_) in enumerate(cases):
        print(f'  if cs_same_launch(a: {a}, x: {x}, xm: {xm}, xhas: {xhas}, b: {b}, y: {y}, ym: {ym}, yhas: {yhas})!={str(bits[j]=="1").lower()}: return false')
    print('  return true')
