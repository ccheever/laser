"""@ref LLP 0048.006#trial-and-decision — byte rows with exact outputs."""
import random


def inputs():
    rng=random.Random(48006)
    def row(n):
        return bytes(rng.randrange(256) for _ in range(n))
    for n in (*range(34),47,48,49,319,320,321,959,960,961,962,1919,1920,1921):
        yield row(3*n),row(4*n)
    for value in [0,127,128,255]:
        yield bytes([value])*99,bytes([value^255])*132
    for i in range(51):
        sample=bytearray(51)
        sample[i]=255
        yield sample,bytes(68)
    for n in [0,1,15,16,17,960,961]:
        for change in [-1,1,2,3,4]:
            if 3*n+change>=0:
                yield row(3*n+change),row(4*n)
                yield row(3*n),row(4*n+change)


def cases():
    for src,dst in inputs():
        if len(src)%3 or len(dst)!=4*(len(src)//3):
            yield src,dst,0,dst
        else:
            result=bytearray([255])*len(dst)
            for channel in range(3):
                result[channel::4]=src[channel::3]
            yield src,dst,1,result


if __name__=='__main__':
    def field(data):
        return '['+','.join(map(str,data))+']'
    for src,dst,status,expected in cases():
        print(field(src),field(dst),'=>',status,field(expected))
