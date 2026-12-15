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
    if not work.exists():
        shutil.copytree(r.parents[1],work,symlinks=True)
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
    replace(src/'clip.rs','fn integer_rect(', """let mut dst=[0;4];
        gp_k::gp_scissor(&crate::pack::path_words(path,t),w,h,&mut dst).unwrap()
        .then(||Rect{x:dst[0],y:dst[1],width:dst[2],height:dst[3]})""")
    replace(src/'clip.rs','pub fn apply(',"""match &self.current {
        ClipState::Unclipped=>shape,
        ClipState::ScissorRect(r)=>crop(&shape,r),
        ClipState::Mask(m)=>crate::adapter::clip(&shape,&crate::pack::mask_words(m),2)
    }""")
    replace(src/'clip.rs','fn crop(', 'crate::adapter::clip(m,&[r.x,r.y,r.width,r.height],1)')
    replace(src/'clip.rs','fn outside(', 'crate::adapter::clip(extent,&crate::pack::mask_words(shape),3)')
    replace(src/'blur.rs','pub fn blur_samples(', """let src=crate::pack::path_words(path,Transform::identity());
        let n=gp_k::gp_blur_samples(&src,sigma,width,height).unwrap();
        (n!=u64::MAX).then_some(n)""")
    replace(src/'blur.rs','pub(crate) fn blur(', """let src=crate::pack::path_words(path,Transform::identity());
        let words=crate::adapter::output(|dst|gp_k::gp_blur(&src,rule as u32,sigma,width,height,cfg!(debug_assertions),dst).unwrap()).unwrap();
        crate::adapter::mask(&words)""")
    env=dict(os.environ,RUSTDOCFLAGS="-L dependency="+str(s),RUSTC_WRAPPER=str(here/'wrapper.py'))
    results={}
    for name,subdir in [('exact-gpu-painter','gpu'),('exact-canvas-painter','.')]:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',name]
        p=subprocess.run(cmd,cwd=work/subdir,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (s/(name+'.log')).write_text(p.stdout)
        totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',p.stdout)
        failures=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
        results[name]=dict(command=' '.join(cmd),exit=p.returncode,counts=[sum(map(int,col)) for col in zip(*totals)],failed=failures)
        print(results[name],flush=True)
        if p.returncode and not failures: print(p.stdout[-1800:])
    e["integration"]=results
