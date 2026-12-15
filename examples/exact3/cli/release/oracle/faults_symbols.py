from batch import refuse

def mutations(run,body,tests):
    tests_read=[
        ('target optional','not target or not archive','not target and not archive','1_0'),
        ('archive required','not target or not archive','not target','2_0'),
        ('precedence','if not target: xcli_p_s','if not archive: xcli_p_s','1_0'),
        ('fault usage','supply a fault','supply fault','0_0'),
        ('archive usage','--symbols <archive-json>','--archive <archive-json>','2_0'),
        ('read fault','i: 0,x: 1)','i: 0,x: 2)','12_0'),
        ('read archive','i: 0,x: 2)','i: 0,x: 1)','12_1'),
        ('fault label','cannot read fault','cannot read file','4_1'),
        ('archive label','cannot read symbols','cannot read archive','5_2'),
        ('as entered','s: fault)','s: symbols)','7_1'),
        ('resolved','s: symbols)','s: fault)','8_2'),
        ('decode error','s: error)','s: fault)','11_2'),
    ]
    tests_lookup=[
        ('refusal','symbolication refused','lookup refused','20_1'),
        ('digest priority','if cmp==1:', 'if cmp==2:','13_0'),
        ('bundle debug','v: want)','v: got)','13_0'),
        ('binary debug','want: want_binary,got: binary','want: binary,got: want_binary','14_0'),
        ('digest type','BundleDigestMismatch','BinaryDigestMismatch','15_0'),
        ('table','x: request+10','x: request+11','52_0'),
        ('panic kind','tag: kind,count:','tag: 0,count:','44_0'),
        ('bytecode module','kind:,module: info[1],count:', 'kind:,module: 0,count:','28_1'),
        ('first missing','site: ids[found]','site: ids[0]','36_1'),
        ('unknown site','UnknownSite(', 'Unknown(', '56_1'),
        ('location order','slots[ids.len+slots[i]]','slots[ids.len+slots[0]]','32_1'),
        ('source file','places.take(end).tail(at+4)','b""','44_1'),
        ('source line','x: places.read_u32_le(end))','x: places.read_u32_le(end+4))','44_1'),
        ('source column','x: places.read_u32_le(end+4))','x: places.read_u32_le(end))','52_1'),
        ('no symbol','b"null"','b"true"','16_1'),
        ('empty symbol','if places.read_u32_le(end+8)==0','if places.read_u32_le(end+8)==1','32_1'),
        ('fatal code','del_summary(kind:,code:,','del_summary(kind:,code: b"",','52_1'),
        ('rollback sequence','number:,reason:', 'number: 0,reason:', '60_0'),
        ('rollback reason','reason: info[2]','reason: 0','68_0'),
        ('rollback exits','exits: info[3]', 'exits: 0', '64_0'),
        ('empty frames','b"]}"','b"}"','24_1'),
        ('frame separator','if i!=0: xcli_p_b','if i==0: xcli_p_b','40_1'),
        ('release text','xcli_p_b(edit d:,edit p:,s: release)','xcli_p_b(edit d:,edit p:,s: code)','28_1'),
        ('summary','xcli_p_b(edit d:,edit p:,s: tmp.take(size))','xcli_p_b(edit d:,edit p:,s: code)','60_0'),
    ]
    cases=[(k,a,b,'symbol_'+op+'_'+case) for op,items in [('read',tests_read),('lookup',tests_lookup)] for k,a,b,case in items]
    return refuse(run,body,tests,['symbols'],cases,12,'release')
