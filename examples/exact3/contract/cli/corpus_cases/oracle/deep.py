import struct


def encode(data,rows):
    # All three overflowing inputs have a regular run beginning after
    # their short prologue. Verify every omitted word before compressing.
    first=64
    def at(i):
        return struct.unpack_from('<5I',data,i*20)
    for period in range(1,9):
        stride=at(first+period)[1]-at(first)[1]
        stop=rows-64
        patch=rows
        for i in range(first+period,stop):
            tag,a,b,line,col=at(first+(i-first)%period)
            n=((i-first)//period)*stride
            if (tag,a+n,b+n,line,col+n)!=at(i):
                if patch!=rows: break
                patch=i
        else:
            extra=data[20*patch:20*(patch+1)]
            return data[:20*(first+period)]+data[20*stop:]+extra,period,first,stop,stride,patch
    raise AssertionError('new long token layout')


def test(frame,literal,index):
    size,_,_,_,rows,_,_,_=struct.unpack_from('<8I',frame)
    data=frame[32:32+size]
    raw=frame[32+size:32+size+20*rows]
    exp,period,first,stop,stride,patch=encode(raw,rows)
    return (f'pub fn test_cli_deep_{index}() -> bool:\n'
            f'  return cli_deep_tokens(src: {literal(data)},expected: {literal(exp)},count: {rows},'
            f'period: {period},first: {first},stop: {stop},stride: {stride},patch: {patch})\n')
