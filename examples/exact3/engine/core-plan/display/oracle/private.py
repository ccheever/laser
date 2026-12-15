"""K-only cases for projection rejection, unpublished prefixes and internal state."""
NONE=0xffffffff

def cases():
    def case(op,a,result=NONE,text=b'',words=(),dst=b''):
        return op,a,text,result,words,dst
    # Header boundaries, widths, malformed instructions, UTF-8 and short loans.
    for a in [[],[0,0],[0,0,1],[1,0,0,1],[0,0,0,1],[0,1,0,0,2,0],
              [0,1,0,256,0,0],[0,1,0,0,0,1],[0,1,0,0,0,1,1,65536,0,0]]:
        yield case(1,a)
    yield case(1,[0,1,0,255,0,0],0)
    yield case(1,[1,0,0,1],NONE,b'\x80')
    for code in [b'\xff',b'\x02\0',b'\0\0']:
        yield case(1,[0,1,0,0,0,1,1,68,0,len(code)],0,code)
    yield case(101,[0,1,0,0,0,1,1,92,0,0])
    yield case(103,[])
    yield case(3,[1])
    yield case(3,[1,1,2],NONE,b'\xc2\xa0')
    yield case(4,[255])
    yield case(104,[87])
    # The same valid frame table can be used without the caller map by
    # list payload guards. A fill jump would land on a When instead.
    yield case(13,[1,1,2,1,0,0,0,0,NONE,2,0,0,0,NONE,0,1,1,1,1,1,0,1,0,0,10],1)
    yield case(13,[0,0,1,0,0,0,0,0,NONE,1,0,0,0,0,0,11],1)
    yield case(13,[0,0,1,0,0,0,0,0,NONE,1,0,0,0,0,0,47],0)
    yield case(12,[1,1,1,1,0,0,0,0,NONE,0,0,1,1,0,0,NONE,NONE,0,0,0],0)
    yield case(12,[1,0,1,0,0,0,0,0,NONE,3,0,0,0,0,0,0])
    yield case(10,[0]*10+[NONE,8,0],1)
    # A successful first initializer cannot conceal a LoadParam in the second.
    slots=[1,0,1,0,0,2,0,0,NONE,0,0,0,0,0,0,0,21,0,0,0,25,
           1,1,40,0,1,2,9,0,40,0,1,2,6,1,40,0,0,31,0]
    yield case(10,slots,0)
    yield case(11,slots,0)
    yield case(110,slots,NONE-1)
    for flag in (0,1):
        for op in (37,):
            yield case(op,[4096,flag*4096],2-flag)
    yield case(20,[0]*8,0)
    yield case(21,[0,0,0,0,1,203,0,4],1,b'none')
    yield case(23,[0]*8+[1,174,0,4,1,174,4,8],0,b'nonetext')
    yield case(23,[0]*8+[1,174,0,4,1,174,4,8],1,b'textnone')
    yield case(28,[1,2,0,1],1)
    yield case(28,[0,1],0)
    yield case(30,[0,NONE,9],9)
    yield case(30,[1,NONE,9],NONE)
    yield case(30,[1,12,9],12)
    yield case(31,[0,1],1)
    yield case(31,[174,0],1)
    yield case(32,[2,0])
    yield case(34,[1,35],1)
    yield case(34,[0,35],0)
    yield case(34,[0,217],1)
    for key,s in enumerate([b'layout.positioned-viewport-geometry',b'layout.positioned-paint-order',
                            b'layout.positioned-paint-order-unlinked',b'layout.computed-offset-basis']):
        yield case(38,[key],len(s),dst=s)
    yield case(39,[65536,0,1],NONE,b'a')
    yield case(39,[65535,0,4],18,b'prop',dst=b'prop.unknown-65535')
    yield case(39,[0,1,5],11,b'stylewidth',dst=b'style.width')
    yield case(40,[2,2,1,1,68,1,15,2],1)
    yield case(40,[2,2,1,1,68,1,15,2,1,68,0,15,2],0)
    yield case(41,[1])
    yield case(41,[1,36,1,0],0)
    yield case(41,[1,37,0,1],3)
    yield case(41,[1,37,0,0],1)
    literal=[1,37,0,1,1,0,0,0,0,0]
    yield case(142,literal)
    yield case(42,[1,37,NONE,*literal[3:]],0)
    yield case(42,[1,37,0,0,1,1,7,0,10,0],2,words=(7,10))
    yield case(42,[1,37,0,0,1,1,7,0,10,1],0)
    yield case(43,[1,7,2,10,3],7,b'aaa')
    yield case(43,[1,7,2,10,3],10,b'aba')
    yield case(44,[1])
    yield case(44,[1,4,0,1,2,0],2,words=(2,0))
    yield case(44,[1,0,1,1,4,0],2,words=(4,0))
    yield case(44,[1,2,0,0,0,0],0)
    yield case(45,[1,37,5,1,37,9,0,37,12],9)
    panel=[0,0,0,1,NONE,0,1,12,1,31,1,0,0,0,0,1,0,0,1,1,0]
    yield case(46,panel,0)
    yield case(46,panel+[0],1,words=(12,))
    yield case(46,[0,1]+panel[2:],1,words=(12,))
    yield case(46,panel[:6]+[2]+panel[7:]+[13,0,33,2,0,0,0,0,0,0,0,0,0,0],1,words=(12,))
    yield case(46,panel[:6]+[2]+panel[7:]+[13,1,65535,2,1,1,0,0,1,1,1,1,1,1],0)
    yield case(50,[1,24,2])
    yield case(50,[1,24,1,2,0,1,0],1)
    yield case(50,[1,26,1,2,1],1)
    yield case(50,[1,26,1,2,0],0)
    yield case(50,[1,26,0,1,1],0)
    child=[0,0,0,0,2,1,23,1,1,0,0,8,0,1,24,1,1,0,8,11,0]
    yield case(51,child,2,b'relative20%')
    for s in [b' 1%',b'1% ',b'f()',b'\xe3\x80\x80']:
        yield case(51,child,0,b'relative'+s)
    yield case(52,[2,NONE,0,0,0,1,1,1,1,0,0,0,0,1],1,words=(0,0,2))
    yield case(52,[0,NONE,0,0,0,1,1,242,1,0,0,0,0,1],0,words=(1,))
    yield case(53,[1,26],21)
    yield case(54,[19,6,1,0,6,1,0],1)
    yield case(54,[2,2,1,0,2,1,0],0)
    yield case(54,[19,1,1,0,1,2,0],0)
    # Existing component or list children can affect ancestor proofs.
    root=[NONE,0,0,0,1,1,0,0,0]
    leaf=[0,0,0,0,0,0,1,0,0]
    for mask,region,result in [(256,1,1),(0,1,2),(256,0,2)]:
        yield case(56,[mask,mask,0,2,1,0,1,region,1,0]+root+leaf,result,words=[0,2][:result])
    for mask,count in [(0,0),(1<<29,1)]:
        yield case(56,[mask,mask,0,2,0,0,1,1,2]+root+leaf,2-count,words=[count,0][:2-count])
    yield case(56,[0,0,0,2,0,0,1,1,2]+root+leaf[:7]+[1,0],1,words=[0])
    yield case(56,[0,0,0,2,0,0,1,1,2]+root+leaf[:8]+[1,1,10,49,0,0,0,0,0,0,0],2,words=[0,0])
    yield case(57,[1,1,1,1,68,1],1)
    yield case(57,[0,1,1,1,68,1],0)
    yield case(58,[1,24],1)
    yield case(58,[1,25],0)
    yield case(210,[1,1,2,2,0,0,0,0,NONE,0,0,0,0,NONE,2,1,1,1,1,1,0,1,1,1,0,NONE,1,2,10,0,40,0,0,26,0],NONE-1)
    # Two equal order words can also serve as the shared empty expression.
    yield case(10,[0,0,0,0,0,0,0,2,0,0,NONE,8,0],1)
    yield case(35,[1],NONE,b'\x80')
    yield case(44,[1,0,0]*3)
    yield case(144,[1,0,0])
    yield case(51,[0,0,0,0,1,1,65535,1,1,1,0,0,1],0)
    yield case(51,[0,0,0,0,1,1,24,1,1,1,0,0,1],0)
    for prop in (28,49):
        row=[1,6,prop,1,0,0,0,0,0,0]
        yield case(56,[1<<29,1<<29,0,2,0,0,1,1,2]+root[:8]+[1]+row+leaf,2,words=[0,0])
    for id,proof in [(10,False),(12,False),(11,True),(65535,True)]:
        row=[1,id,49,1,1,0,0,1,1,0]
        yield case(56,[1<<29,1<<29,0,2,0,0,1,1,2]+root+leaf[:8]+[1]+row,2-int(proof),words=[int(proof),0][:2-int(proof)])
    yield case(14,[1,1,2,1,0,0,0,0,NONE,2,0,0,0,NONE,0,1,1,1,1,1,0,1,0,0,10],0)
    yield case(59,[1,9,1,1,1],7,b'ab',dst=b'style.b')
    yield case(59,[0,9,1,1,1],6,b'ab',dst=b'prop.a')
    yield case(59,[0,9,0,1,0],14,b'b',dst=b'prop.unknown-9')
    yield case(60,[2,3,4,2],1)
    yield case(60,[0,3,4,2],0)
    yield case(61,[2,2],0)
    yield case(61,[19,2],1)
    yield case(52,[0,NONE,0,0,0,1,1,1,1,0,0,0,0,2],3,words=[0])
    # Bottom is declared first. An invalid top short-circuits its callback.
    insets=[0,0,0,0,3,1,23,1,1,0,0,8,2,1,26,1,0,0,8,8,2,1,24,1,0,0,8,8,2]
    yield case(51,insets,5,b'relative')
    yield case(51,insets[:-1]+[0],0,b'relative')
    yield case(51,insets[:-1]+[1],4,b'relative')
    yield case(20,[256]+[0]*7)
    yield case(20,[0]*5)
    yield case(20,[0]*9)
    # Non-shared grid guards reject a second caller even when it duplicates
    # the first. Payload guards can follow the identical diamond.
    shared=[1,1,2,2,0,0,0,0,NONE,0,0,0,0,NONE,2,1,0,1,1,1,0,1,1,1,0,1]
    yield case(12,shared+[0,1,0],0)
    yield case(14,shared+[0,0,10],1)
    height=[1,1,1,1,0,0,0,1]
    yield case(52,[0,NONE,0,0,0,2]+height*2,0,words=[1])
    yield case(52,[0,NONE,0,0,0,1,1,1,0,1,0,0,0,1],0,words=[1])
    for keyword,token,ok in [(b'block',0,1),(b'block',1,0),(b'grid',0,0)]:
        yield case(52,[0,NONE,0,0,0,2,1,31,1,1,token,0,len(keyword),2]+height,ok,keyword,words=[1+ok])
    # A nonliteral, offset needle must compare the last byte as well.
    for key,span,answer in [(b"none",4,1),(b"nonE",4,0),(b"non",3,0),(b"none",5,NONE)]:
        yield case(21,[0,0,0,0,1,203,1,1+span],answer,b"x"+key)
    yield case(21,[0,0,0,0,1,203,1,0],NONE,b"x")
    # An empty append can start at capacity. The radix writer emits at
    # least one digit even for zero and refuses insufficient space.
    for cap,start,s,ret in [(0,0,b'',0),(0,1,b'',NONE),(2,1,b'a',2),(1,1,b'a',NONE)]:
        yield case(300,[cap,start],ret,s)
    for cap,start,x,ret in [(1,0,0,1),(2,1,9,2),(2,1,10,NONE),(2,0,10,2),(0,0,0,NONE)]:
        yield case(301,[cap,start,x],ret)
    for lo,hi,start,ret in [(2,2,2,1),(2,1,2,0),(2,3,1,0),(0,2,0,1),(0,1,1,0)]:
        yield case(302,[lo,hi,start],ret,b'ab')
    for raw in [b'\x03\0\0\0\0(',b'\x02\0\0\0\0)',b'\x02\0\0\0\0(\0',b'']:
        yield case(303,[],NONE,raw)
    yield case(303,[],1,b'\x02\1\0\0\0(')
    # The sentinel following the empty string table belongs to the next
    # row. Treating its node type as an end offset would match the word.
    yield case(304,[0,1,0,6,0,0],0,b'inline')
    prefix=[1,1,0,7,0,0,1,1,68,7]
    push=b'\x02\0\0\0\0'
    for code,hit in [(b'\x3d',0),(b'\x3c',0),(push,1),(push[:-1],0),(b'\x09\0\0'+push,1)]:
        yield case(1,prefix+[7+len(code)],3*hit,b'justify'+code,words=[0,68,324] if hit else [])
    yield case(1,prefix[:-1]+[6,7],NONE,b'justify')
    yield case(1,prefix+[6],NONE,b'justify')
    yield case(1,prefix+[8],NONE,b'justify')
    yield case(1,[0,1,0,1,0,1,1,65535,0,0],0)
    for kind,style,hit in [(0,31,0),(1,30,0),(1,31,1)]:
        yield case(1,[1,1,0,6,0,0,2,kind,style,6,11,1,6,11,11],3*hit,b'inline'+push,
                   words=[0,6,256] if hit else [])
    yield case(401,[0,1,0,1,0,1,1,92,0,0],3,words=[0,92,348])
    yield case(3,[0,1,2],NONE,b'\xffx')
    yield case(3,[0,1,2],NONE,b'x\xff')
    yield case(3,[0,1,1],NONE,b'')
    yield case(3,[0,1,0],NONE,b'x')
