import itertools
from random import Random
rng=Random(0x1836)
kind='src/native/kind.rs'
pub='src/native/publication.rs'
mod='src/native/mod.rs'
support.extend([extract(kind,'const SQLITE_HEADER','fn absent'),extract(pub,'const MARKER:', 'impl NativeDirectory'),
                extract(mod,'fn incarnation_name','/// The host')])
header=b'SQLite format 3\0'
staged=header+bytes(52)+b'EXST'
marker=b'exact-native-ancestor-v1\n'


def corrupted(s):
    return [(s,)]+[(s[:i]+bytes([s[i]^1])+s[i+1:],) for i in range(len(s))]


def generate(s):
    return f'''let mut raw={s}.to_vec();
    let pos=(seed as usize>>8)%raw.len();
    if i%7!=0 {{raw[pos]=seed as u8;}}
    if i%5==0 {{for v in raw.iter_mut() {{*v=seed as u8;}}}}
    let bytes=raw.as_slice();'''


case('fh_database',kind,'prefix::<16>(path, false)?.as_ref() == Some(SQLITE_HEADER)','&bytes',corrupted(header),
     answer='Some(<&[u8;16]>::try_from(bytes).unwrap()) == Some(SQLITE_HEADER)',
     replace='prefix::<16>(path, false)?.is_some_and(|bytes| CALL)',generated=generate('SQLITE_HEADER'))
case('fh_staged_database',kind,'bytes.starts_with(SQLITE_HEADER) && &bytes[68..72] == b"EXST"','&bytes',corrupted(staged),
     generated=generate('[SQLITE_HEADER.as_slice(),&[0;52],b"EXST"].concat()'))
case('fh_native_version',kind,'(2..=4).contains(&v)','v.into()',[(n,) for n in [0,1,2,3,4,5,65535]],before='let v=version as u16;')
leaves=[b'',b'.stag',b'.stage',b'.stages',b'..stage',b'0'*31,b'0'*33,b'f'*32,b'abcde0'*5+b'ff',b'0'*32+b'.stage']
leaves+=[b'0'*i+bytes([n])+b'f'*(31-i) for i in (0,15,31) for n in (0,47,48,57,58,96,97,102,103,127)]
case('fh_numbered_reserved',kind,'native_names && (leaf.ends_with(".stage") || incarnation_name(leaf))','native_names,leaf.as_bytes()',
     itertools.product([True,False],leaves),before='let native_names=enabled; let leaf=std::str::from_utf8(leaf).unwrap_or_default();',
     generated='''let mut name=vec![b'a'; [0,6,31,32,32,32,33,255][i%8]];
     if !name.is_empty() {let pos=(seed as usize>>8)%name.len();name[pos]=seed as u8;}
     if i%5==0 {name.extend_from_slice(b".stage");}
     let enabled=i%7!=0; let leaf=std::str::from_utf8(&name).unwrap_or_default().as_bytes();''')
case('fh_marker',pub,'bytes.as_slice() != MARKER','&bytes',corrupted(marker)+[(b'',),(marker[:-1],),(marker+b'x',)],
     answer='bytes == MARKER',replace='!CALL',generated=generate('MARKER')+' let bytes=&bytes[..if i%6==0 {pos} else {bytes.len()}];')
case('fh_foreign_entries',pub,'!marked && (first.is_some() || second.is_some())','marked, first.is_some(), second.is_some()',
     itertools.product([False,True],repeat=3),before='let first=first.then_some(()); let second=second.then_some(());')
case('fh_short_stage',pub,'bytes.len() + suffix.len() <= 255','bytes.len() as u64,suffix.len() as u64',
     [(n,m) for m in (0,6,12) for n in (0,1,254-m,255-m,256-m,257,4096)]+[(rng.randrange(500),rng.randrange(30)) for _ in range(24)],
     before='let bytes=vec![0u8;size as usize];let suffix=".".repeat(suffix as usize);')
case('fh_prepare_parent',pub,'parent.parent().is_some() && !pending.contains(&parent)','parent.parent().is_some(), pending.contains(&parent)',
     itertools.product([False,True],repeat=2),before='let parent=std::path::Path::new(if above {"/dir"} else {"/"});let pending=if published {vec![parent]} else {vec![]};')
method=extract(pub,'    fn publish_ancestor(', '\n}\n\npub(super) fn resolve_partition')
support.append((oracle/'ancestor.rs').read_text().replace('ORIGINAL',method))
# Branches at final presence, pending marker, hidden stage, witness,
# staged presence and the ordinary stage name. Include both outcomes of
# every operation, with failures at each prefix including rollback.
traces=set()
for head in (b'\0\1\1',b'\0\1\0\1',b'\0\1\0\0\1',b'\0\1\0\0\0',b'\0\0\0\0',b'\0\0\0\1\0\0',b'\0\0\0\1\0\1'):
    path=head+bytes(15)
    for i in range(16):
        prefix=path[:i]
        traces.update((prefix,prefix+b'\2',prefix+b'\2\0',prefix+b'\2\2'))
case('fh_publish_ancestor',pub,method,'&replies',[(s,) for s in sorted(traces)],
     answer='ancestor::run(replies)',replace=(oracle/'adapter/publish.rs').read_text().rstrip(),
     generated='''let mut data=[0u8;16];
     for (j,v) in data.iter_mut().enumerate() { *v=((seed>>j)&1) as u8; }
     if i%3!=0 {data[(seed>>16) as usize%16]=2;}
     let replies=&data[..i%17];''')
