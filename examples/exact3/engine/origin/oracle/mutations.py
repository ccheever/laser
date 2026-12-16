mutations=[('place+1','place+2'),('bits&4','bits&2'),('bits|2','bits|4'),
           ('first[i]=prev','first[i]=0'),('accepted or refused','accepted and refused'),
           ('number>=limit','number>limit'),('if repeated: return 2','if repeated: return 1'),
           ('links&31','links&15'),('links=links|64','links=links|32'),
           ('b"served-v2"','b"served-v3"'),('dst[x+1]=1','dst[x+1]=2'),
           ('owner!=1','owner==1'),('counter!=row.counter','counter==row.counter'),
           ('if not fits:','if fits:'),('state.closed!=0: return 2','state.closed==0: return 2'),
           ('if value==1: return 1','if value==2: return 1'),('ids[i]==slot','ids[i]!=slot'),
           ('code.offset==target.offset','code.offset!=target.offset'),('checked<sites','checked>sites'),
           ('if op==1 or op==2','if op==1 and op==2'),('status<300','status<=300'),
           ('n>9007199254740991','n>=9007199254740991'),('state.replaced_rows=state.replaced_rows+%value','state.replaced_rows=state.replaced_rows+%1'),
           ('if paged: state.staged=0','if not paged: state.staged=0')]
mutations += [('version!=1','version!=2'),('tag==2 or tag==3','tag==2 and tag==3'),
              ('code[5]=40','code[5]=41'),('if offer==2','if offer==3'),
              ('dst[at+i]=text[i]','dst[at+i]=text[0]'),('pair[0]=ticket','pair[0]=0'),
              ('if accepted: return 4','if accepted: return 6'),
              ('return scroll and','return scroll or'),('sample>=0.0','sample>0.0'),
              ('eo_token_matches(log:, p:, token:)','not eo_token_matches(log:, p:, token:)')]
mutations += [('ops[i*2]==33','ops[i*2]==32'),('b"exactTime"','b"exacttime"'),
              ('elapsed: elapsed or wake','elapsed: elapsed and wake')]
mutations += [('elem==shape','elem!=shape'),('c=c+32','c=c+31'),
              ('built==session','built!=session'),('dynamic or not configured','dynamic and not configured')]
mutations += [('route==2 or route==3','route==2 and route==3'),('return 0x8000000000000003','return 0x8000000000000002')]
mutations += [('if source: return 4','if source: return 3'),('previous<4','previous<3')]
mutations += [('return 14+count*3','return 13+count*3'),('let shape=eo_shape_id(s)','let shape=eo_shape_id(s)^1')]
mutations += [('if tag==4: return 516','if tag==4: return 515'),('if op!=1 and queued','if op==1 and queued'),
              ('if failure==2: return 5','if failure==2: return 6'),('if body: return 0','if not body: return 0'),
              ('if field==0: return false','if field==0: return true'),('if detail and shape','if detail or shape'),
              ('if operation==1: return n|1','if operation==1: return n|2'),
              ('if names.len-p<4','if names.len+p<4'),('if count>rows.len','if count>=rows.len')]
mutations += [('48+x%10','48+x%16'),('for j in 0..<count: p=eo_after(s:, at: p)\n\treturn p+8','\n\treturn p+8'),
              ('as_u8(n>>16)','0'),('as_u8(n>>24)','0'),('0..<4: code[i+1]','0..<3: code[i+1]')]
