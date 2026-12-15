// Native differential over generated, well-formed and damaged inputs.
// Compile against the original crate. No expected output comes from the join.
use exact_game_render_core::*;
use exact_game_core::Data;
use exact_gpu_device::ShaderKey;
mod k {include!("abi/unit.rs");}
include!("tokens.rs");
include!("tracks.rs");

// Three cases in track_text.rs examine constants or raw WGSL directly.
// Run the exact text through both renderer implementations as well.
fn replay_tracks() -> usize {
    let inputs = track_inputs();
    for text in inputs {
        let expected = Shader::assemble("snippet", text);
        let mut actual = vec![0; expected.text.len()];
        let written = k::rc_assemble(text.as_bytes(), false, &mut actual).unwrap();
        assert_eq!(written, actual.len() as u64);
        assert_eq!(actual, expected.text.as_bytes());
        let mut at = 0;
        for (first, end) in tokens(text) {
            assert_eq!(k::rc_next_token(text.as_bytes(), at).unwrap(),
                ((first as u64) << 32) | end as u64);
            at = end as u32;
        }
        assert_eq!(k::rc_next_token(text.as_bytes(), at).unwrap(), 0);
    }
    inputs.len()
}

#[derive(Clone,Copy,Data)]
struct Empty {}
const N:usize=1_000_000;
fn next(seed:&mut u64)->usize {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed>>32) as usize
}
fn main(){
    let tracks = replay_tracks();
    let mut seed=849153312u64;
    let mut ok=0;
    let mut bad=0;
    let mut scopes=0;
    let mut token_count=0;
    let mut cases=0;
    let mut hashes=0;
    let mut prefix=0;
    let mut tokens_seen=Vec::new();
    let mut scratch=vec![0;8192];
    let mut mask=vec![0;8192];
    let mut key=[0;32];
    let mut baseline=ShaderKeys::default();
    let spaces=[" ","\t","\n","\r\n","\u{b}","\u{c}","\u{85}","\u{200e}","\u{200f}","\u{2028}","\u{2029}","/* /* */ */","//x\n"];
    let body=["return A;","/* effect */A;", "let b=1.2;","a.A;","//A\nA;","A();","_1z;","let t=3.e4;","@builtin(position) A;"];
    let mut parts=vec![];
    for i in 0..4096 {
        let s=spaces[next(&mut seed)%spaces.len()];
        let local=body[next(&mut seed)%body.len()];
        let text=format!("const{s}A={i};fn{s}effect(){{{local}}}");
        // The public constructor accepts static shader modules. Keep a bounded
        // module corpus for the life of the oracle, varying namespaces per call.
        let name:&'static str=Box::leak(text.into_boxed_str());
        parts.push((name,ShaderSnippet::new::<Empty>("effect",name,&[])));
    }
    for i in 0..N{
        let (source,snippet)=&parts[next(&mut seed)%parts.len()];
        let ns=format!("k{i}");
        let extra=spaces[next(&mut seed)%spaces.len()];
        let generated=format!("{source}{extra}{ns}");
        let src=generated.as_bytes();
        let mut at=0;
        for (a,b) in tokens(&generated){
            let pair=k::rc_next_token(src,at).unwrap();
            assert_eq!(pair,((a as u64)<<32)|b as u64,"seed {seed} input {generated:?} pos {at}");
            at=b as u32;
        }
        assert_eq!(k::rc_next_token(src,at).unwrap(),0,"seed {seed} input {generated:?}");
        token_count+=1;
        let mut cursor=0;
        tokens_seen.clear();
        loop{
            let span=k::rc_next_token(source.as_bytes(),cursor).unwrap();
            if span==0 {break}
            tokens_seen.push(span);
            cursor=span as u32;
        }
        let expected=snippet.assemble(&ns);
        let n=k::rc_scope(source.as_bytes(),ns.as_bytes(),&tokens_seen,false,&mut mask,&mut scratch).unwrap();
        assert_eq!(n,expected.len() as u64,"seed {seed} scope {source:?} {ns}");
        assert_eq!(&scratch[..n as usize],expected.as_bytes(),"seed {seed} scope {source:?} {ns}");
        scopes+=1;
        let timed=i%2!=0;
        let text=if timed{Shader::assemble_with_time("x",&generated)}else{Shader::assemble("x",&generated)};
        let n=k::rc_assemble(src,timed,&mut scratch).unwrap() as usize;
        assert_eq!(n,text.text.len(),"seed {seed} prelude {generated:?}");
        assert!(&scratch[..n]==text.text.as_bytes(),"seed {seed} prelude {generated:?}");
        prefix+=1;
        let digest=text_digest(&generated);
        assert_eq!(k::rc_text_digest(src).unwrap(),digest,"seed {seed} digest {generated:?}");
        assert!(k::rc_text_key(src,&mut key).unwrap());
        assert_eq!(key,text_key(&generated).0,"seed {seed} SHA {generated:?}");
        hashes+=1;
        baseline.0.clear();
        let count=next(&mut seed)%5;
        for j in 0..count{
            let title=match next(&mut seed)%5{0=>"".into(),1=>"λ".into(),2=>"\0\n".into(),3=>ns.clone(),_=>format!("producer{j}")};
            let words=(0..next(&mut seed)%7).map(|_|next(&mut seed) as u32).collect();
            baseline.0.insert(Selection{name:title,words},Row{key:ShaderKey(key),text:digest});
        }
        let mut data=baseline.encode();
        let mut p=k::rc_bundle_begin(baseline.0.len() as u32,&mut scratch).unwrap() as usize;
        for (s,r) in &baseline.0{
            p+=k::rc_bundle_append(s.name.as_bytes(),&s.words,&r.key.0,r.text,&mut scratch[p..]).unwrap() as usize;
        }
        assert_eq!(&scratch[..p],data.as_slice(),"seed {seed} encode {baseline:?}");
        let len=data.len();
        let pos=next(&mut seed)%len;
        match i%10 {
            0=>data.truncate(pos),
            1=>data[pos]=(i/10) as u8,
            2=>data[8..12].copy_from_slice(&u32::MAX.to_le_bytes()),
            3 if len>12=>data[12..16].copy_from_slice(&u32::MAX.to_le_bytes()),
            4 if len>12=>data[16]=255,
            5=>data.extend(src),
            6 if len>12=>{data.extend_from_within(12..);data[8]*=2;},
            7=>data[pos]^=128,
            8=>data[0]=0,
            _=>()
        }
        let expected=ShaderKeys::decode(&data);
        let end=k::rc_bundle_end(&data).unwrap() as usize;
        match expected{
            Ok((table,tail))=>{
                assert_eq!(end,data.len()-tail.len(),"seed {seed} decode {data:?}");
                let mut pos=12;
                for (sel,row) in &table.0{
                    let pair=k::rc_bundle_row(&data,pos as u32).unwrap();
                    let a=pair as u32 as usize;
                    let b=(pair>>32) as usize;
                    assert_eq!(&data[pos+4..a-4],sel.name.as_bytes(),"seed {seed} {data:?}");
                    let words=data[a..b].chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap()));
                    assert!(words.eq(sel.words.iter().copied()),"seed {seed} {data:?}");
                    assert_eq!(&data[b..b+32],&row.key.0,"seed {seed} {data:?}");
                    assert_eq!(&data[b+32..b+40],&row.text.to_le_bytes(),"seed {seed} {data:?}");
                    pos=b+40;
                }
                assert_eq!(pos,end);
                ok+=1;
            }
            Err(e)=>{
                assert_eq!(end,0,"seed {seed} decode {data:?}: {e}");
                bad+=1;
            }
        }
        cases+=1;
    }
    println!("{{\"track_inputs\":{tracks},\"tables\":{cases},\"accepted\":{ok},\"refused\":{bad},\"tokens\":{token_count},\"namespaces\":{scopes},\"assembly\":{prefix},\"hashes\":{hashes}}}");
}
