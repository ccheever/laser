"""Expected effect sequences, spelled out independently of the transition function."""
def tests(lit):
    rows=[]
    def add(count,steps,faults=(),status=0):
        def unpack(x):
            op,_,idx=x.partition('.')
            return int(op),int(idx or '0')
        ops,indices=zip(*(unpack(s) for s in steps.split()))
        rows.append(f'pub fn test_cli_fs_commit_{len(rows)}() -> bool:\n\tfacets fuel\n\treturn cli_fs_trace(n: {count},ops: {lit(ops)},indices: {lit(indices)},failures: {lit(faults)},final: {status})')
    first='2 3 4 5 6 7 8 9 22 10 11 12'
    add(1,first)
    add(1,'2',[2],1)
    add(1,'2 3',[3],1)
    add(1,'2 3 4 17',[4],1)
    add(1,'2 3 4 5 17',[5],1)
    add(1,'2 3 4 5 6 18 19 17',[6],1)
    add(1,'2 3 4 5 6 18 19',[6,19],3)
    add(1,'2 3 4 5 6 7',[7],3)
    add(1,'2 3 4 5 6 7 8 14',[8,14],3)
    add(1,'2 3 4 5 6 7 8 14 15',[8,15],3)
    add(1,'2 3 4 5 6 7 8 9 22',[22],9)
    add(1,first+' 13',[12])
    add(1,first+' 13',[12,13],3)
    for fail in [9,10,11]:
        prefix=first.split()[:first.split().index(str(fail))+1]
        steps=' '.join(prefix)+' 20'
        add(1,steps,[fail,20],3)
        add(1,steps+' 21',[fail,21],3)
        add(1,steps+' 21',[fail])
    stage='2 3 4 4.1 5.1'
    add(2,stage+' 17.1 17',[5],1)
    ready=stage+' 6.1 7.1 8'
    add(2,ready+' 14 15 17.1 17 16',[8],2)
    rename=ready+' 8.1 9'
    add(2,rename+' 22 9.1 10.1 11.1 12.1')
    add(2,rename+' 20 21 21.1',[9])
    add(3,'2 3 4 4.1 4.2 5.2 6.2 7.2 8 8.1 8.2 9 22 9.1 9.2 10.2 11.2 12.2')
    return '\n'.join(rows)+'\n'
