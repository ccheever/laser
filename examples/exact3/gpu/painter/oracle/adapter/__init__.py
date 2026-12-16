from . import geometry
from . import driver
from . import engine
from pathlib import Path
import os,re,shutil,subprocess
here=Path(__file__).parent

def replace(file,signature,body):
    src=file.read_text()
    i=src.index('{',src.index(signature))
    j=i+1
    depth=1
    while depth:
        depth+=int(src[j]=='{')-int(src[j]=='}')
        j+=1
    file.write_text(src[:i+1]+'\n'+body+'\n'+src[j-1:])

def integrate(s,r,run,e):
    work=s/'adapted'
    # A previous disposable tree contains symlinks which copytree cannot
    # recreate in place. Start every integration from the pinned sources.
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(r.parents[1],work,symlinks=True,
                    ignore=shutil.ignore_patterns(".git","target"))
    src=work/'gpu/painter/src'
    shutil.copytree(r/'src',src,dirs_exist_ok=True)
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_k",s/"abi/painter.rs",
        "-L",s,"-lstatic=gp","-o",s/"libgp_k.rlib")
    for name in ['pack','path']:
        shutil.copyfile(here/(name+'.rs'),src/('pack.rs' if name=='pack' else 'adapter.rs'))
    with (src/'lib.rs').open('a') as f:
        f.write('\nextern crate self as painter_types;\nmod pack;\nmod adapter;\n')
    replace(src/'lib.rs','pub fn unbounded','gp_k::gp_unbounded(self as u32).unwrap()')
    replace(src/'destination.rs','pub fn reads_destination','gp_k::gp_reads_destination(self as u32).unwrap()')
    replace(src/'path.rs','pub fn take(','''let mut remaining=self.0 as u64;
        let ok=gp_k::gp_take(&mut remaining,points as u64).unwrap();
        self.0=remaining as usize;
        ok.then_some(()).ok_or(Exhausted)''')
    for name,device in [('flatten_within','true'),('user_contours_within','false')]:
        replace(src/'path.rs','pub fn '+name+'(',f'crate::adapter::flatten(self,t,{device},left)')
    replace(src/'stroke.rs','pub fn stroke_within(',"""let src=crate::pack::stroke_words(&cs,style,t);
        let mut credit=[left.0 as u64];
        let result=crate::adapter::output(|dst|gp_k::gp_stroke(&src,&mut credit,dst).unwrap());
        left.0=credit[0] as usize;
        result.map(|words|crate::adapter::contours(&words))""")
    replace(src/'raster.rs','pub(crate) fn raster_contours(',"""let words=crate::pack::contour_words(cs);
        let result=crate::adapter::output(|dst|gp_k::gp_raster(&words,rule as u32,w,h,cfg!(debug_assertions),dst).unwrap()).unwrap();
        crate::adapter::mask(&result)""")
    file=src/'clip.rs'
    file.write_text(file.read_text().replace('stack: Vec<ClipState>', 'stack: Vec<(gp_k::gp_ClipFrame, Option<Rc<SparseStripMask>>)>, depth: u64').replace('stack: vec![],','stack: vec![], depth: 0,'))
    replace(file,'pub fn save(', '''let mut saved=gp_k::gp_ClipFrame::default();
        let mut rect=[0;5];
        let (words,lease):(&[u32],_)=match &self.current {
            ClipState::Unclipped => (&[0],None),
            ClipState::ScissorRect(r) => {
                rect.copy_from_slice(&[1,r.x,r.y,r.width,r.height]);
                (&rect,None)
            }
            ClipState::Mask(m) => (&[2],Some(Rc::clone(m))),
        };
        let slot=gp_k::gp_save(&mut self.depth,words,&mut saved).unwrap();
        assert_ne!(slot,u64::MAX);
        self.stack.resize_with(self.depth as usize,Default::default);
        self.stack[slot as usize]=(saved,lease)''')
    replace(file,'pub fn restore(', '''let slot=gp_k::gp_restore(&mut self.depth).unwrap();
        if slot==u64::MAX { return }
        let (row,lease)=std::mem::take(&mut self.stack[slot as usize]);
        self.current=match row.tag {
            0 => ClipState::Unclipped,
            1 => ClipState::ScissorRect(Rect{x:row.x,y:row.y,width:row.w,height:row.h}),
            2 => ClipState::Mask(lease.unwrap()),
            _ => unreachable!(),
        }''')
    replace(file,'pub fn clip(', '''let current=crate::pack::state_words(&self.current);
        let src=crate::pack::path_words(path,t);
        let state=crate::adapter::output(|dst|
            gp_k::gp_push_clip(&current,&src,rule as u32,self.width,self.height,cfg!(debug_assertions),dst).unwrap()).unwrap();
        self.current=crate::adapter::state(&state)''')
    replace(file,'pub(crate) fn extent(', '''match &self.current {
        ClipState::Mask(m)=>(**m).clone(),
        ClipState::ScissorRect(r)=>crate::adapter::clip(&SparseStripMask::default(),&[r.x,r.y,r.width,r.height],4),
        _=>crate::adapter::clip(&SparseStripMask::default(),&[0,0,self.width,self.height],4)
    }''')
    replace(src/'clip.rs','pub fn apply(',"""match &self.current {
        ClipState::Unclipped=>shape,
        ClipState::ScissorRect(r)=>crop(&shape,r),
        ClipState::Mask(m)=>crate::adapter::clip(&shape,&crate::pack::mask_words(m),2)
    }""")
    replace(src/'clip.rs','fn crop(', 'crate::adapter::clip(m,&[r.x,r.y,r.width,r.height],1)')
    replace(src/'clip.rs','fn outside(', 'crate::adapter::clip(extent,&crate::pack::mask_words(shape),3)')
    replace(src/'blur.rs','pub fn blur_samples(', """let src=crate::pack::path_words(path,Transform::identity());
        let mut n=0;
        gp_k::gp_blur_samples(&src,sigma,width,height,&mut n).unwrap().then_some(n)""")
    replace(src/'blur.rs','pub(crate) fn blur(', """let src=crate::pack::path_words(path,Transform::identity());
        let words=crate::adapter::output(|dst|gp_k::gp_blur(&src,rule as u32,sigma,width,height,cfg!(debug_assertions),dst).unwrap()).unwrap();
        crate::adapter::mask(&words)""")
    shutil.copyfile(here/'tiles.rs',src/'tile_adapter.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('mod tile_adapter;\n')
    replace(src/'gpu_blur.rs','pub fn gaussian_weights(', """let mut dst=[0;36];
        let r=gp_k::gp_gaussian_weights(sigma,&mut dst).unwrap();
        (r,dst.map(f32::from_bits))""")
    replace(src/'gpu_blur.rs','pub(crate) fn plan_tiles(', 'crate::tile_adapter::plan(op,canvas_w,canvas_h)')
    replace(src/'gpu_blur.rs','pub(crate) fn encode_blur_uniform(', """let mut words=dst_rect.map(f32::to_bits).to_vec();
        words.extend(dst_size);
        words.extend(src_offset.map(|v|v as u32));
        words.extend(src_max);
        words.extend([radius,tint.is_some() as u32]);
        words.extend(tint.unwrap_or_default().map(f32::to_bits));
        words.extend(weights.map(f32::to_bits));
        let (origin,w)=mask_origin.unwrap_or_default();
        words.extend([origin,w,mask_origin.is_some() as u32]);
        let mut dst=[0;64];
        assert!(gp_k::gp_uniform(&words,&mut dst).unwrap());
        std::array::from_fn(|i|dst[i/4].to_le_bytes()[i%4])""")
    shutil.copyfile(here/'document.rs',src/'document.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('extern crate self as exact_gpu_painter;\nmod document;\n')
    replace(src/'glyph.rs','pub fn decode_exgl(', """let mut words=vec![0;bytes.len()+5];
        let n=gp_exgl::gp_decode_exgl(bytes,&mut words).unwrap();
        if n<0 {
            // Rust's error API promises a static lifetime. Intern K's text by status.
            static TEXT: [std::sync::OnceLock<String>;16]=[const {std::sync::OnceLock::new()};16];
            let mut buffer=[0;64];
            let len=gp_exgl::gp_exgl_error((-n) as u32,&mut buffer).unwrap();
            let text=std::str::from_utf8(&buffer[..len as usize]).unwrap();
            let saved=TEXT[(-n) as usize].get_or_init(||text.to_owned());
            assert_eq!(saved,text);
            return Err(saved.as_str())
        }
        Ok(crate::document::unpack(&words[..n as usize]))""")
    replace(src/'glyph.rs','pub fn encode_exgl_v3(', """let words=crate::document::words(doc);
        let mut bytes=vec![0;words.len()*4];
        let n=gp_exgl::gp_encode_exgl_v3(&words,&mut bytes).unwrap();
        bytes.truncate(usize::try_from(n).unwrap());
        bytes""")
    geometry.transforms(src,replace)
    geometry.blur(src,replace)
    geometry.raster(src,replace)
    engine.install(src,replace)
    driver.install(src,replace)
    from .wrapper import externs
    # Cargo runs rustdoc outside the rustc wrapper. Share the same list
    # and keep paths containing spaces intact in the encoded form.
    flags=["-L","dependency="+str(s),*externs(s)]
    env=dict(os.environ,RUSTDOCFLAGS=" ".join(flags),CARGO_ENCODED_RUSTDOCFLAGS="\x1f".join(flags),
             RUSTC_WRAPPER=str(here/'wrapper.py'))
    control=dict(os.environ,CARGO_TARGET_DIR=str(s/'control-target'))
    e['stock']={}
    e['integration']={}
    for name,subdir in [('exact-gpu-painter','gpu'),('exact-gpu-painter-ignored','gpu'),('exact-canvas-painter','.')]:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',name.removesuffix('-ignored')]
        if name.endswith('-ignored'):
            cmd.extend(['--lib','--','--ignored','--test-threads=1'])
        for key,root,config,prefix in [('stock',r.parents[1],control,'stock-'),('integration',work,env,'')]:
            p=subprocess.run(cmd,cwd=root/subdir,env=config,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (s/(prefix+name+'.log')).write_text(p.stdout)
            totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',p.stdout)
            failures=sorted(re.findall(r'^test (.+?) \.\.\. FAILED$',p.stdout,re.M))
            counts=[sum(map(int,col)) for col in zip(*totals)]
            docs=re.findall(r'Doc-tests (\w+).*?test result: (\w+)\.',p.stdout,re.S)
            built=(bool(counts) and sum(counts)>0 and counts[1]==len(failures)
                   and (p.returncode==0 if not failures else p.returncode==101)
                   and 'error[' not in p.stdout and 'could not compile' not in p.stdout
                   and 'doctest failed' not in p.stdout and 'process didn' not in p.stdout
                   and (name!='exact-gpu-painter' or ('exact_gpu_painter','ok') in docs))
            result=dict(command=' '.join(cmd),exit=p.returncode,counts=counts,failed=failures,
                        complete=built,doctests=dict(docs))
            if failures:
                result["diagnostics"]=sorted(set(re.findall(r'^called .+ on an .+ value: .+$',p.stdout,re.M)))
            e[key][name]=result
            print(key,result,flush=True)
            if not built: print(p.stdout[-1800:])
    # Require the same executed totals and exact failure names. Compilation
    # errors, missing tests and doctest failures cannot be baseline failures.
    e['integration_match']=all(row['complete'] and e['stock'][name]['complete'] and
        all(row[k]==e['stock'][name][k] for k in ('counts','failed','exit','doctests'))
        for name,row in e['integration'].items())
