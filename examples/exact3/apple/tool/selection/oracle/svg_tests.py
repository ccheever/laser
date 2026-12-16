"""Compare accepted root IDs with the complete original vector lowerer."""
from roster_tests import c_bytes

BYTES=("nodes","bindings","code","spans","text")
WORDS=("derives","theme","regions")

def workspace(row):
    n=len(row["nodes"])//66
    room=2048 if len(row["text"])>1024 else 512
    return {"edges":3*n,"offsets":n+1,"children":n,"roots":n,"tmp":n,
            "a":room,"b":room,"tape":room}


def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in BYTES:
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in WORDS:
        blob=b"".join(n.to_bytes(4,"little") for n in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(1,len(r[k]))}]=fixed_new()",
                      f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false",
                      f"\tlet {k}={k}_buf.as_slice().take({len(r[k])})"])
    args=["nodes:","bindings:","derives:","pool: code","spans:","text:","theme:","parents: regions"]
    for k,n in workspace(r).items():
        lines.append(f"\tvar {k}: FixedArray[u32, {max(1,n)}]=fixed_new()")
        args.append(f"edit {k}: {k}.as_mut_slice().take_mut({n})")
    lines.append("\tlet count=at_selection_svg_roots("+", ".join(args)+")")
    lines.append(f"\tif count!={len(r['svg_roots'])}: return false")
    for j,site in enumerate(r["svg_roots"]):
        lines.append(f"\tif roots[{j}]!={site}: return false")
    return "\n".join(lines+["\treturn true\n"])


def comparison(r):
    lines=["{"]
    for k in BYTES:
        b=bytes.fromhex(r[k])
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){c_bytes(b)},{len(b)}}};')
    for k in WORDS:
        items=",".join(str(n)+"u" for n in r[k]) or "0"
        lines.extend([f"static const uint32_t {k}_buf[]={{{items}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    work=workspace(r)
    for k,n in work.items():
        lines.append(f"uint32_t {k}[{n+1}];{k}[{n}]=89;")
    def call(short):
        args=["nodes","bindings","derives","code","spans","text","theme","regions"]
        for k,n in work.items():
            size=str(n-1 if k==short else n) if k not in ("a","b","tape") else "room"
            args.append(f"(LaserMutSliceU32){{{k},{size}}}")
        return "laser_at_selection_svg_roots("+",".join(args)+",&id)"
    lines.append("uint32_t room=0;")
    if work["roots"]:
        for k in ("edges","offsets","children","roots","tmp"):
            lines.append(f"if({call(k)}||id!=UINT32_MAX)return 1;")
    lines.extend(["for(;;){",f"if({call(None)})return 1;","if(id!=UINT32_MAX-1)break;",
                  "if(room=="+str(work["a"])+")return 1;room=room?2*room:1;}",
                  f"if(id!={len(r['svg_roots'])})return 1;"])
    for j,site in enumerate(r["svg_roots"]):
        lines.append(f"if(roots[{j}]!={site})return 1;")
    for k,n in work.items():
        lines.append(f"if({k}[{n}]!=89)return 1;")
    return lines+["}"]


def boundaries():
    # The Rust generator verifies both three-case limits against lower_plan.
    # Keep the arrays in static storage, well outside the stack budget.
    return r"""
    {
        enum {nmax=65537};
        static uint8_t nodes[33*nmax];
        static uint32_t edges[3*nmax], offsets[nmax+1], children[nmax], roots[nmax], tmp[nmax];
        static const uint32_t pad=0;
        LaserSliceU32 none={&pad,0};
        uint32_t scratch[3];
        // Empty input needs no index storage. Reuse one small tree to
        // check invalid parents, sorted ties and region markers.
        uint32_t region[]={UINT32_MAX,1,4};
        static const uint8_t order[]={0,3,2,2};
        for(uint32_t trial=0;trial<6;trial++){
            uint32_t n=trial==0?0:trial==1?1:4;
            for(uint32_t i=0;i<n;i++){
                uint8_t *p=nodes+33*i;
                p[0]=i?14:7;
                memset(p+5,255,4);
                p[9]=order[i];
                memset(p+29,255,4);
            }
            memset(nodes+1,255,4);
            nodes[34]=trial==2?4:0;
            uint32_t nr=trial==4?3:trial==5?1:0;
            memset(tmp,0xff,5*sizeof *tmp);
            if(laser_at_selection_svg_roots((LaserSliceU8){nodes,33*n},empty,none,
                empty,empty,empty,none,(LaserSliceU32){region,nr},
                (LaserMutSliceU32){edges,3*n},(LaserMutSliceU32){offsets,n?n+1:0},
                (LaserMutSliceU32){children,n},(LaserMutSliceU32){roots,n},
                (LaserMutSliceU32){tmp,n},(LaserMutSliceU32){scratch,0},
                (LaserMutSliceU32){scratch+1,0},(LaserMutSliceU32){scratch+2,0},&id))return 1;
            uint32_t want=trial==2?UINT32_MAX:(trial!=0 && trial!=4);
            if(id!=want||(id==1 && roots[0]!=0))return 1;
            if(trial>=3){
                // The sorted index is private work. Verify the order
                // consumed by the walker separately from root IDs.
                if(children[0]!=2||children[1]!=3||children[2]!=1)return 1;
                for(uint32_t i=0;i<4;i++){
                    if(edges[3*i+1]!=order[i]||tmp[i]!=(trial==4 && i==1))return 1;
                }
                if(tmp[4]!=UINT32_MAX)return 1;
            }
        }
        // Missing dimensions legally omit a shape and still admit the
        // root. Inspect the geometry tape for a 2 by 3 rectangle.
        nodes[33]=20;
        nodes[33+17]=2;
        uint8_t size[]={1,0,0,0,0,0,0,10,0,0,0,1, 1,1,0,10,0,0,0,10,0,0,0,1};
        uint8_t numbers[]={0,0,0,0,0,0,0,0,64,40, 0,0,0,0,0,0,0,8,64,40};
        uint32_t tape[9]={0};
        tape[8]=77;
        if(laser_at_selection_svg_roots((LaserSliceU8){nodes,66},(LaserSliceU8){size,24},
            none,(LaserSliceU8){numbers,20},empty,empty,none,none,
            (LaserMutSliceU32){edges,6},(LaserMutSliceU32){offsets,3},
            (LaserMutSliceU32){children,2},(LaserMutSliceU32){roots,2},
            (LaserMutSliceU32){tmp,2},(LaserMutSliceU32){scratch,0},
            (LaserMutSliceU32){scratch+1,0},(LaserMutSliceU32){tape,8},&id))return 1;
        if(id!=1||roots[0]||tape[0]!=3||tape[3]!=0x40000000||tape[4]!=0x40400000||tape[8]!=77)return 1;
        memset(nodes,0,4*33);
        for(uint32_t i=0;i<nmax;i++){
            uint8_t *p=nodes+33*i;
            p[0]=i?14:7;
            memset(p+5,255,4);
            memset(p+29,255,4);
        }
        memset(nodes+1,255,4);
        for(uint32_t n=65535;n<=nmax;n++){
            roots[0]=UINT32_MAX;
            if(laser_at_selection_svg_roots((LaserSliceU8){nodes,33*n},empty,none,
                 empty,empty,empty,none,none,(LaserMutSliceU32){edges,3*n},
                 (LaserMutSliceU32){offsets,n+1},(LaserMutSliceU32){children,n},
                 (LaserMutSliceU32){roots,n},(LaserMutSliceU32){tmp,n},
                 (LaserMutSliceU32){scratch,0},(LaserMutSliceU32){scratch+1,0},
                 (LaserMutSliceU32){scratch+2,0},&id))return 1;
            if(id!=(n<=65536)||(id&&roots[0]))return 1;
        }
        static uint8_t bindings[12*65536];
        static const uint8_t expr[]={3,40};
        for(uint32_t i=0;i<65536;i++){
            uint8_t *b=bindings+12*i;
            b[0]=1; b[1]=97+(i%2); b[7]=2; b[11]=1;
        }
        for(uint32_t limit=65534;limit<=65536;limit++){
            uint32_t n=1+(limit+1)/2;
            for(uint32_t i=1;i<n;i++){
                uint32_t start=2*(i-1);
                uint8_t *p=nodes+33*i;
                p[13]=start; p[14]=start>>8;
                p[17]=(limit-start<2)?1:2;
            }
            roots[0]=UINT32_MAX;
            if(laser_at_selection_svg_roots((LaserSliceU8){nodes,33*n},
                 (LaserSliceU8){bindings,12*limit},none,(LaserSliceU8){expr,2},empty,
                 empty,none,none,(LaserMutSliceU32){edges,3*n},
                 (LaserMutSliceU32){offsets,n+1},(LaserMutSliceU32){children,n},
                 (LaserMutSliceU32){roots,n},(LaserMutSliceU32){tmp,n},
                 (LaserMutSliceU32){scratch,0},(LaserMutSliceU32){scratch+1,0},
                 (LaserMutSliceU32){scratch+2,0},&id))return 1;
            if(id!=(limit<=65535)||(id&&roots[0]))return 1;
        }
    }"""
