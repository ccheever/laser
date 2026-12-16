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
            at = u32::try_from(end).unwrap();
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
// One timed registration must never change a plain registration's words.
// Use real Registrar and Renderer calls for the expected selection lists.
struct SelectionProbe(u32, bool);
impl Producer for SelectionProbe {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("probe");
        r.shader("@vertex fn v() -> @builtin(position) vec4f { return vec4f(0.0); } @fragment fn f() -> @location(0) vec4f { return vec4f(1.0); }");
        r.shader_part(7, &[self.0]);
        if self.1 { r.displayed_tick(); }
        r.pipeline(Pipeline::new(Role::Color, "v", &[]).procedural().fragment("f"));
    }
    fn sync(&mut self, _: &Changes<'_>, _: &mut Records<'_>) {}
    fn draw(&self, _: Role, _: &mut Pass<'_>) {}
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

fn registration_cases() -> usize {
    let mut seed=8129453u64;
    let mut corpus=Vec::new();
    for mask in 0..256 {
        let mut renderer=Renderer::new(Default::default(),1,mask+1);
        renderer.record_selections().unwrap();
        let mut inputs=Vec::new();
        for j in 0..8 {
            let word=u32::try_from(next(&mut seed)).unwrap();
            renderer.add(SelectionProbe(word, mask & (1<<j)!=0));
            inputs.push(word);
        }
        corpus.push((inputs,renderer.selections()));
    }
    let mut passes=0;
    for i in 0..N {
        let mask=next(&mut seed)%corpus.len();
        let (inputs,expected)=&corpus[mask];
        let id=seed;
        let mut uniform=k::rc_uniform_new().unwrap();
        let mut rows=[k::RcRegistrationState::default();8];
        for (j,row) in rows.iter_mut().enumerate() {
            *row=k::rc_registration_new(id,u32::try_from(j).unwrap()).unwrap();
            assert!(k::rc_registration_set(row,0,mask&(1<<j)!=0).unwrap());
            k::rc_uniform_publish(&mut uniform,*row,32).unwrap();
        }
        let mut snapshot=k::RcSlotTable::default();
        assert!(k::rc_keys_snapshot(id,u32::try_from(expected.len()).unwrap(),uniform,&rows,&mut snapshot).unwrap(),
                "seed {seed} mask {mask} case {i}");
        assert_eq!((snapshot.renderer,snapshot.slots),(id,expected.len() as u64));
        let j=next(&mut seed)%rows.len();
        let arena=[seed as u32,7,1,inputs[j],u32::try_from(i).unwrap()];
        let range=k::RcSelection{name:1, words:1, count:3};
        let mut actual=[0;5];
        let timed=k::rc_registration_has(rows[j],0).unwrap();
        let n=k::rc_selected_words(range,&arena,timed,&mut actual).unwrap() as usize;
        assert_eq!(&actual[..n],expected[j].as_ref().unwrap().words,"seed {seed} mask {mask} index {j}");
        passes+=1;
    }
    passes
}

#[derive(Clone, Copy, Data)]
struct Params { x: f32, y: f32 }
const FIELDS: &[SnippetField] = &[
    SnippetField { name: "x", blend: FieldBlend::Blend },
    SnippetField { name: "y", blend: FieldBlend::Step },
];

fn snippet_cases() -> (usize, usize) {
    // Collide each refusal with all lower-priority failures. No failed
    // pack may touch its output, including a slot product past u32::MAX.
    for (expected, slots, a, b) in [
        (1, 32, 131, 132), (1, 32, 132, 131), (2, 32, 132, 132),
        (3, 33, 132, 132), (3, u32::MAX, 132, 132),
    ] {
        let mut buf = [0xaa; 64];
        assert_eq!(k::rc_snippet_pack(slots, &[1; 33], &[0; 132][..a], &[0; 132][..b],
                                      &mut buf).unwrap(), expected);
        assert_eq!(buf, [0xaa; 64]);
    }
    assert_eq!(k::rc_snippet_pack(u32::MAX, &[], &[], &[], &mut []).unwrap(), 4);
    assert!(!k::rc_snippet_blend(u32::MAX, 0, &[0], &[0; 32], &mut [0; 4]).unwrap());
    for (shape, code) in [(0, 1), (1, 2), (2, 3), (3, 3)] {
        assert_eq!(k::rc_shader_snippet_module(shape, b"", b"x", &[2], &[255], false, 0,
                                                &mut Default::default()).unwrap(), code);
    }
    let module = ShaderSnippet::new::<Params>("f", "fn effect(){}", FIELDS);
    let mut seed = 7324093;
    let special = [0, 0x80000000, 1, 0x807fffff, 0x7f800000, 0xff800000,
                   0x7fc00023, 0xff800013, 0x3f7fffff, 0x3f800000, 0x3f800001];
    let mut nans = 0;
    for i in 0..N {
        let mut sample = |j: usize| if i < special.len() { special[(i+j)%special.len()] }
                                    else { u32::try_from(next(&mut seed)).unwrap() };
        let phase = sample(0);
        let a: [u32; 8] = std::array::from_fn(|j| sample(j+1));
        let b: [u32; 8] = std::array::from_fn(|j| sample(j+2));
        let values = |bits: [u32; 8]| -> [[f32; 4]; 2] {
            std::array::from_fn(|r| std::array::from_fn(|c| f32::from_bits(bits[4*r+c])))
        };
        let expected = module.pack::<3>(&values(a), &values(b));
        let mut bytes = [0xaa; 100];
        assert_eq!(k::rc_snippet_pack(3, &[0,1], &a, &b, &mut bytes).unwrap(), 0);
        assert_eq!(bytes.as_slice(), expected, "pack seed {seed}");
        let mut out = [0; 8];
        assert!(k::rc_snippet_blend(3, phase, &[0,1], &bytes, &mut out).unwrap());
        let answer = module.blend::<3>(&expected, f32::from_bits(phase));
        for (j, value) in answer.iter().flat_map(|v| v.value).enumerate() {
            if j < 4 && value.is_nan() {
                assert!(f32::from_bits(out[j]).is_nan(), "NaN seed {seed} lane {j}");
                nans += 1;
            } else {
                assert_eq!(out[j], value.to_bits(), "blend seed {seed} lane {j}");
            }
        }
    }
    assert!(nans > 0);
    (N, nans)
}

// Artificially bound each slice to 71,000 bytes so a source that fits
// alone, a source too large by itself and a split UTF-8 scalar all
// exercise exactly the shipping adapter without a multi-GiB allocation.
mod rc_native {
    pub fn rc_assemble(text: &[u8], timed: bool, dst: &mut [u8]) -> Result<u64, super::k::LaserError> {
        if text.len()>71_000 || dst.len()>71_000 {return Err(super::k::LaserError::OverflowTrap)}
        super::k::rc_assemble(text,timed,dst)
    }
    pub use super::k::rc_shader_line;
}
mod staged {
    pub struct Shader {pub name: &'static str, pub text: String}
    include!("shader_adapter.rs");
}
fn part_cases() -> usize {
    let mut count=0;
    for timed in [false,true] {
        let prefix=Shader::assemble("p","").text.len()+if timed {17} else {0};
        let edge=71_000-prefix;
        for len in [0,edge-1,edge,edge+1,65535,65536,65537,71000,71001,131072,1048576] {
            let mut src="a".repeat(len);
            if len>65539 {src.replace_range(65535..65539, "𐀀");}
            let (expected, actual)=if timed {
                (Shader::assemble_with_time("p",&src), staged::Shader::assemble_with_time("p",&src))
            } else {
                (Shader::assemble("p",&src), staged::Shader::assemble("p",&src))
            };
            assert_eq!(actual.name,expected.name);
            assert_eq!(actual.line(usize::MAX),expected.line(usize::MAX));
            assert!(actual.text==expected.text,"timed={timed} len={len}");
            count+=1;
        }
    }
    count
}

fn main(){
    let part_count=part_cases();
    let (snippets,nans)=snippet_cases();
    let registrations=registration_cases();
    let tracks = replay_tracks();
    let mut seed=849153312u64;
    let mut ok=0;
    let mut bad=0;
    let mut scopes=0;
    let mut token_count=0;
    let mut cases=0;
    let mut hashes=0;
    let mut prefix=0;

    let mut scratch=vec![0;8192];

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
        let comment=match i%4 {
            0=>"/* /*/ x */ y",
            1=>"x /* /*/ */ */ w",
            2=>"x /* /**/ */ w",
            _=>"",
        };
        let generated=format!("{source}{extra}{ns} {comment}");
        let src=generated.as_bytes();
        let mut at=0;
        for (a,b) in tokens(&generated){
            let pair=k::rc_next_token(src,at).unwrap();
            assert_eq!(pair,((a as u64)<<32)|b as u64,"seed {seed} input {generated:?} pos {at}");
            at=u32::try_from(b).unwrap();
        }
        assert_eq!(k::rc_next_token(src,at).unwrap(),0,"seed {seed} input {generated:?}");
        token_count+=1;
        let expected=snippet.assemble(&ns);
        let n=k::rc_scope(source.as_bytes(),ns.as_bytes(),false,&mut [0],&mut scratch).unwrap();
        assert_eq!(n,expected.len() as u64,"seed {seed} scope {source:?} {ns}");
        assert_eq!(&scratch[..n as usize],expected.as_bytes(),"seed {seed} scope {source:?} {ns}");
        scopes+=1;
        let timed=i%2!=0;
        let text=if timed{Shader::assemble_with_time("x",&generated)}else{Shader::assemble("x",&generated)};
        let n=k::rc_assemble(src,timed,&mut scratch).unwrap() as usize;
        assert_eq!(n,text.text.len(),"seed {seed} prelude {generated:?}");
        assert!(&scratch[..n]==text.text.as_bytes(),"seed {seed} prelude {generated:?}");
        let whole = if i < 512 { i } else { usize::MAX - i };
        assert_eq!(k::rc_shader_line(whole.try_into().unwrap()).unwrap(),
                   u64::try_from(text.line(whole)).unwrap());
        let module = text.text.as_bytes();
        let lines = module[..module.len()-src.len()].iter().filter(|&&c| c == 10).count();
        assert_eq!(k::rc_shader_origin(module,module,src).unwrap(), i64::try_from(lines).unwrap());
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
            let words=(0..next(&mut seed)%7).map(|_|u32::try_from(next(&mut seed)).unwrap()).collect();
            baseline.0.insert(Selection{name:title,words},Row{key:ShaderKey(key),text:digest});
        }
        let mut data=baseline.encode();
        let mut p=k::rc_bundle_begin(u32::try_from(baseline.0.len()).unwrap(),&mut scratch).unwrap() as usize;
        for (s,r) in &baseline.0{
            let range=k::RcSelection{name:1,words:1,count:s.words.len().try_into().unwrap()};
            let mut pool=vec![u32::try_from(i).unwrap()];
            pool.extend_from_slice(&s.words);
            pool.push(seed as u32);
            p+=k::rc_bundle_append(range,s.name.as_bytes(),&pool,&r.key.0,r.text,&mut scratch[p..]).unwrap() as usize;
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
                    let pair=k::rc_bundle_row(&data,u32::try_from(pos).unwrap()).unwrap();
                    let a=usize::try_from(pair & u64::from(u32::MAX)).unwrap();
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
    println!("{{\"assembly_parts\":{part_count},\"snippets\":{snippets},\"nan_lanes\":{nans},\"registrations\":{registrations},\"track_inputs\":{tracks},\"tables\":{cases},\"accepted\":{ok},\"refused\":{bad},\"tokens\":{token_count},\"namespaces\":{scopes},\"assembly\":{prefix},\"hashes\":{hashes}}}");
}
