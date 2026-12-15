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
    yield case(40,[2,2,1,1,1,68,1,15,2],1)
    yield case(40,[2,2,1,1,1,68,1,15,2,1,68,0,15,2],0)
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
    yield case(57,[1,1,1,1,1,68,1],1)
    yield case(57,[0,1,1,1,1,68,1],0)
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
    # Frame headers, each arm field, and one call row at a time.
    header=[1,0,1,0,0,0,0,0]
    arm=[NONE,2,0,0,0]
    guard=[0,0,10]
    yield case(13,[0]*7+guard)
    yield case(13,[2]+header[1:]+arm+guard)
    yield case(13,header+arm[:-1]+guard)
    yield case(13,header+arm+guard,1)
    for field,x in enumerate([1,3,1,2,2]):
        yield case(13,header+arm[:field]+[x]+arm[field+1:]+guard)
    yield case(13,header+[NONE,2,0,1,0]+guard,0)
    # A cyclic malformed parent is bounded by the arm count when
    # following parents without fills.
    for depth,ok in [(0,1),(1,1),(2,0)]:
        yield case(13,header+[0,2,0,0,0]+[0,depth,10],ok)
    calls=header[:3]+[1]+header[4:]+arm
    caller=[0,1,NONE,0]
    yield case(13,calls+caller[:-1]+guard)
    yield case(13,calls+caller+guard,1)
    for field,x in enumerate([1,2,1,1]):
        yield case(13,calls+caller[:field]+[x]+caller[field+1:]+guard)
    diamond=[1,0,3,2,0,0,0,0]+arm*3+[1,1,0,1,1,1,0,2]+guard
    yield case(114,diamond,NONE-1)
    yield case(414,diamond,1,words=[2,0,1])
    yield case(13,header+arm+[0,0,12])
    yield case(13,header+arm+[0,0,47],1)
    # Initializing an empty graph never installs a fill map.
    yield case(305,[0]*8,0)
    yield case(305,[1]+[0]*7,0)
    yield case(305,diamond,1)
    for opcode,arg,ok in [(9,0,0),(36,0,1),(37,0,0),(39,0,0),(40,0,1),(48,0,0),
                          (49,0,0),(29,0,1),(29,NONE,0),(31,NONE,0),(32,NONE,1)]:
        yield case(10,[0]*8+[0,1,opcode,arg,NONE,8,0],ok)
    for invalid in [[0,0,0,12],[NONE,2,0,12],[NONE,0,2,12],[NONE,0,0,17]]:
        yield case(10,[0,0,0,0,1,0,0,0]+invalid+[1,0,NONE,12,0])
    # A dependency can follow the reader in the table. Revisit the
    # deferred derive after resolving its source.
    yield case(10,[1,1,1,0,2,0,0,0]+arm+[NONE,0,0,21,NONE,0,0,25]+
               [1,1,7,1,1,0,1,1,7,0,0,27,0],1,words=[0,0])
    # Successful prop arguments must not acquire a late flag.
    yield case(10,[1,1,1,1,1,0,1,0]+arm+[0,1,NONE,NONE]+
               [0,0,1,25,0,NONE,25,0,1,0,0,25,0],1,words=[0])
    # Local capture clears late even when the global input slot was late.
    yield case(10,[1,0,1,0,0,2,0,0]+arm+[NONE,1,0,21,0,0,0,21]+
               [1,1,6,0,0,21,0],1,words=[0,0])
    # A settled alias requires exactly LoadSlot, Return.
    for body,readiness in [([6,0,40,0],1),([6,0,3,0],4),([6,0,40,0,3,0],4)]:
        yield case(10,[0,0,0,0,1,1,0,1,NONE,0,0,17,NONE,1,0,17,0,1,len(body)//2]+
                   body+[NONE,17,0],1,words=[readiness])
    # Ten words fit the status and arm tables but no alternate path.
    pending=diamond[:-3]
    pending[5]=1
    pending.extend([0,0,0,35,1,1,10,0,0,35,0])
    yield case(410,pending,NONE-1,words=[12,0,0,0,2,0,0,0,0,0])
    yield case(10,pending,1,words=[0,0,0,0,2,0,0,0,0,0,2,0,1])
    yield case(306,[0]*8)
    yield case(23,[0]*8+[1,203,0,4],2,b'none')
    yield case(23,[0]*8+[0,174,0,4],2,b'none')
    yield case(20,[255,0,0,0,1,65535,0,0],0)
    for kind,id,end in [(2,0,0),(1,65536,0),(1,1,1)]:
        yield case(20,[0]*4+[kind,id,0,end])
    for row in [[],[2],[1,3]]:
        yield case(28,row)
    yield case(60,[])
    yield case(60,[NONE])
    for ident in (34,35,36,48,60,61,62):
        yield case(34,[1,ident],int(ident in (35,48,60,61)))
    for raw in (b'\xffx',b'x\xff',b'\xc2\xa0'):
        yield case(39,[1,1,1],NONE,raw)
        yield case(59,[1,1,1,1,1],NONE,raw)
    for bad in [[65536,0,0],[0,2,0],[0,0,1],[1,0]]:
        yield case(39,bad)
    for parent,kind in [(3,1),(2,0),(2,2)]:
        yield case(40,[2,parent,kind,1,1,68,1,15,2],0)
    # Only the slot needs space for this alternate. A final empty
    # expression must not hide a missed retry while building readiness.
    yield case(410,pending[:-3]+[1,0,0,39,0],NONE-1,words=[12,0,0,0,2,0,0,0,0,0])
    grid=[1,65535,0,1,1,1,0,1,0,1]
    yield case(42,grid,0)
    yield case(42,grid[:-1])
    for i in [0,1,3,4,5,7,9]:
        yield case(42,grid[:i]+[grid[i]+1]+grid[i+1:])
    for ids in [[],[0,5],[0,1,0,2,0,3,0]]:
        yield case(43,ids)
    yield case(444,[1,2,0,1,3,0],2,words=[2,0])
    yield case(444,[1,2,0,1,1,1],2,words=[2,0])
    yield case(444,[1,2,1,1,2,1],2,words=[2,1])
    # Block proof shape, display witnesses, inserted and direct children.
    yield case(446,[0]*4,0)
    yield case(446,panel,0,words=[NONE,12,1,1])
    yield case(146,panel)
    yield case(46,panel[:3])
    yield case(46,panel[:-1])
    yield case(46,panel+[1])
    yield case(46,panel[:4]+[1]+panel[5:])
    yield case(46,panel[:5]+[256]+panel[6:])
    for col,limit in [(0,1),(1,1),(2,1),(8,1),(9,65535),(10,2),(11,1),(12,1),(14,0)]+[(i,1) for i in range(15,21)]:
        yield case(46,panel[:col]+[limit+1]+panel[col+1:])
    for col in range(3):
        yield case(46,panel[:col]+[1]+panel[col+1:],1,words=[12])
    for guard in (0,1):
        yield case(46,panel[:15]+[0,0,0,0,0,guard],1-guard,words=[12][:1-guard])
    yield case(46,panel[:10]+[2]+panel[11:],0)
    for typ,bad in [(0,0),(1,0),(2,1)]:
        yield case(46,[0,0,0,2]+panel[4:]+[0,typ,0],bad,words=[12][:bad])
    for kind,id,tag,word,bad in [(1,23,0,b'static',0),(1,23,1,b'static',1),(1,23,0,b'fixed',1),
                                 (1,31,0,b'',1),(0,31,0,b'',0),(1,22,0,b'',1),(1,5,0,b'',1)]:
        extra=[13,kind,id,2,0,tag,0,len(word),0,0,0,0,0,0]
        yield case(46,panel[:6]+[2]+panel[7:]+extra,bad,word,words=[12][:bad])
    # Cache writes, malformed parent projections, and empty witnesses.
    yield case(51,[NONE],0)
    yield case(151,[0])
    yield case(52,[0,NONE,0,0,0,0],0,words=[1])
    yield case(52,[0,NONE,0,0,0,2,0,9,1,0,0,0,0,0]+height,1,words=[2])
    yield case(52,[0,NONE,0,0,0,2,0,33,1,0,0,0,0,0]+height,0,words=[1])
    simple=[0,0,0,0,1,1,23,1,1,0,0,8,1]
    yield case(51,simple,2,b'relative')
    yield case(51,simple,0,b'absolute')
    for k in (1,2):
        yield case(51,simple[:k]+[1]+simple[k+1:],0,b'relative')
    for i,x in [(5,2),(6,65536),(7,2),(8,2),(9,2),(10,9),(11,9),(12,3)]:
        yield case(51,simple[:i]+[x]+simple[i+1:],NONE,b'relative')
    for tag in [0,1,6,7]:
        yield case(54,[19,tag,0,0,tag,0,0],int(1<=tag<=6))
    yield case(55,[],0)
    yield case(307,[2,0,1,2],2)
    yield case(307,[3],NONE)
    # Root proof and edge classifications. A non-style ordinal is
    # independent of its style operand.
    for id,ok in [(33,0),(45,0),(46,1)]:
        yield case(308,[0,id,0,0,0,0,0,0,0,0],ok)
    for prop in [0,1,2,3,6,9,11,14,27,28,34,35,39,40,43,44,48,49,52,53]:
        yield case(308,[1,0,prop,0,0,0,0,0,0,0],int(prop in (0,3,27,44,48,53)))
    for prop,word,zero,kw,bp,ok in [(6,b'block',0,0,0,1),(14,b'static',0,0,0,1),
                                   (1,b'',0,0,10000,1),(2,b'',0,0,9999,0),
                                   (40,b'',0,1,0,1),(43,b'',0,0,0,0),
                                   (28,b'0px',0,0,0,1),(39,b'',1,0,0,1),(34,b'',1,1,0,0)]:
        for token in [0,1]:
            yield case(308,[1,0,prop,1,token,0,len(word),zero,kw,bp],ok and not token,word)
    gap=[1<<29,1<<29,0,2,0,0,1,1,2]
    for k,x in [(1,1),(2,1),(3,255),(5,0)]:
        yield case(56,gap+root[:k]+[x]+root[k+1:]+leaf,2,words=[0,0])
    for k,x in [(1,2),(2,2),(3,256),(5,2),(6,2),(7,2)]:
        yield case(56,gap+root[:k]+[x]+root[k+1:]+leaf)
    yield case(56,gap+root+leaf[:-1]+[1])
    yield case(56,gap[:7]+[2,2]+root+leaf)
    yield case(56,gap[:7]+[1,3]+root+leaf)
    yield case(56,gap+root+leaf+[1])
    for k,x in [(0,2),(1,65536),(3,2),(4,2),(5,1),(6,1),(7,2),(8,2)]:
        row=[0]*10
        row[k]=x
        yield case(56,gap+root+leaf[:-1]+[1]+row)
    for terminal,word,dialog in [(0,b'dialog',0),(1,b'dialog',1),(1,b'div',0)]:
        row=[0,33,0,1,0,0,len(word),0,0,0]
        yield case(56,gap[:2]+[terminal]+gap[3:]+root+leaf[:-1]+[1]+row,
                   2-dialog,word,words=[0,0][:2-dialog])
    for token in (0,1):
        row=[1,23,14,1,token,0,0,0,1,0]
        yield case(56,gap+root+leaf[:-1]+[1]+row,1+token,words=[1-token,0][:1+token])
    yield case(61,[2])
    yield case(61,[2,1,1])
    yield case(62,[2,1])
    # An unsafe panel without a candidate emits nothing. In particular,
    # a disabled choice cannot cause a refusal through a themed keyword.
    yield case(46,[1]+panel[1:10]+[2]+panel[11:],0)
    yield case(46,panel[:10]+[2]+panel[11:]+[0],0)
    # Shared ranges project one visit per node, even with one backing binding.
    shared = [0,2,0]+[1,0,1,1,92,0,0]*2
    yield case(401,shared,6,words=[0,92,348,1,92,348])
    yield case(401,shared,NONE,words=[0,92,348])

    # Both the callback request and result need a present parent.
    for button in [0,NONE]:
        for present in [0,1,2]:
            expected = present if present<2 else NONE
            request = [button,button,1,present,1,68,1]
            yield case(57,request,expected)
            yield case(40,request+[15,2],expected)
    for row in [[1,68,0],[0,68,1],[1,67,1]]:
        yield case(57,[2,2,1,1]+row,0)
    yield case(40,[2,2,1])
    yield case(40,[2,2,1,1],0)
    yield case(40,[2,2,1,1,1])
    yield case(57,[2,2,1,1,1,68])
    yield case(57,[2,2,1,1,1,68,1,1])
    yield case(57,[2,2,0,1,1,68,1],0)
    for depth in (127,128,129):
        a=[0,0,0,depth+1,0,0,1,depth,0]
        for i in range(depth+1):
            a.extend([i-1 if i else NONE,0,0,0,int(i<depth),0,0,0,0])
        words=[0] if depth<=128 else [0,2]
        yield case(56,a,len(words),words=words)
    for limit,pos,size,ok in [(NONE,NONE,1,0),(NONE,NONE-1,2,0),
                             (NONE,NONE,0,1),(NONE,NONE-1,1,1),(NONE-1,NONE,0,0),
                             (NONE,1,NONE,0),(NONE,0,NONE,1),(0,0,0,1)]:
        yield case(309,[limit,pos,size],ok)
    # Overlong request, exact catalogue boundaries, and empty second span.
    yield case(58,[1,24,0])
    yield case(58,[1])
    yield case(59,[1,65535,0,0,0],19,dst=b'style.unknown-65535')
    yield case(59,[1,1,0,1,0],6,dst=b'style.')
    yield case(59,[0,0,1,0,1],6,b'x',dst=b'prop.x')
    for row in [[0,0,2,0,0],[0,0,0,2,0],[0,0,0,0,1],[2,0,0,0,0],[1,65536,0,0,0]]:
        yield case(59,row)
    # A3. Query a valid relative child against each state of the parent loan.
    for state,answer in [(0,2),(1,0),(2,1),(3,NONE),(NONE,NONE)]:
        yield case(310,[state]+simple,answer,b'relative')
    # A6. The first overflowing arm count used to be indistinguishable
    # from an ordinary truncated table. Multiplying it by five traps.
    for count in (1,NONE//5,NONE//5+1,NONE):
        yield case(12,[0,0,count,0,0,0,0,0,NONE,0,0])
    # A7. A slot read at the count must not read the following words
    # as the row of an available root slot.
    for count in (0,1):
        for arg in (0,1,2):
            pc=8+count*4+2
            yield case(10,[0,0,0,0,0,count,0,0]+[NONE,0,0,pc]*count+
                       [NONE,0,1,1,6,arg,NONE,pc,0],int(arg<count))
    # A9. A fill jumps to its caller unless the fill is itself a body.
    for body in (0,1):
        yield case(12,[1,1,2,1,0,0,0,0,NONE,0,0,0,body,NONE,0,1,0,0,
                       1,1,0,1,0,1,0],1-body)
    # A10. Derive 0 can be read only by its caller. Passing it as the
    # argument of prop 1 makes the prop late. Settled derive 2 reads
    # that prop, making its own result unavailable at the final guard.
    for captured in (0,1):
        graph=[1,1,1,1,3,0,1,0,NONE,0,0,0,1,0,captured,NONE,0,
               0,0,0,33, 0,0,1,33, 0,0,0,39, 1,0,35,0,
               1,0, 1,1,7,0, 1,1,7,1, 1,1,7,2, 0,43,0]
        for op in (10,11):
            yield case(op,graph,captured,words=[0,0,0] if captured else [2,1,4])
    # A11. The TextInput exception applies to overflow wrap only.
    for kind in (1,5):
        yield case(1,[0,1,0,kind,0,1,1,204,0,0],3,words=[0,204,460])
