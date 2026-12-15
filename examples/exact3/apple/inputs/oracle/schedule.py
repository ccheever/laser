"""Private controller cases for feature-gated call orders and failed opens."""

def cases():
    result=''
    for i,(mode,modules,window,kept,success,trace) in enumerate([
        (0,0,0,0,1,[1,2,3,6,7,8]),
        (0,1,0,0,1,[1,2,3,4,6,7,8]),
        (0,0,1,0,1,[1,2,3,5,6,7,8]),
        (0,1,1,0,1,[1,2,3,4,5,6,7,8]),
        (1,0,0,0,1,[9,1,2,10,11,6,7,8]),
        (1,0,0,1,1,[9,1,2,10,12,6,7,8]),
        (1,0,0,0,0,[9,1,2,10,11,8]),
        (1,0,0,1,0,[9,1,2,10,12,8]),
        (2,0,0,0,1,[9,1,2,13,6,8]),
        (2,0,1,0,1,[9,1,2,13,14,6,8]),
    ]):
        result+=f'pub fn test_ai_schedule_{i}() -> bool:\n\tvar cursor: FixedArray[u32,1]=fixed_new()\n'
        args=', '.join(k+': '+('true' if v else 'false') for k,v in
                       zip(['modules','window','kept','success'],[modules,window,kept,success]))
        for prev,n in zip([0]+trace,trace+[0]):
            result+=f'\tif ai_advance(edit cursor: cursor.as_mut_slice(), mode: {mode}, completed: {prev}, {args})!={n}: return false\n'
        result+='\treturn cursor[0]==0\n'
    return result
