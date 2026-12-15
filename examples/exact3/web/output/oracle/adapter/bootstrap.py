from pathlib import Path as P
import shutil,subprocess,os
source=P('oracle/adapter/vendor/delivery')

def build(work):
    scratch=work/'delivery'
    scratch.mkdir(exist_ok=True)
    modules='lib origin parse serialize sha512 field ed25519 threshold epoch release verify'.split()
    (scratch/'trust.lsrk').write_text('\n'.join((source/'trust'/(m+'.lsrk')).read_text() for m in modules))
    shutil.copy(source/'startup.lsrk',scratch)
    beam=subprocess.check_output([os.environ['LASER'],'lower-k',scratch/'trust.lsrk'],text=True)
    std=P('../../../../std')
    (scratch/'trust.lsr').write_text((std/'sha256.lsr').read_text()+'\n'+(std/'utf8.lsr').read_text()+'\n'+beam)
    for name in ['trust','startup']:
        subprocess.run([os.environ['LASER'],'build',name+('.lsr' if name=='trust' else '.lsrk'),'--symbol-prefix','web_output_del_','--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'],cwd=scratch,check=True)

def install_bootstrap(tree,rust,work):
    scratch=work/'delivery'
    package=tree/'delivery/delivery-k'
    package.mkdir(exist_ok=True)
    # Cargo caches build script paths across copies of a workspace.
    import hashlib
    version='0.0.'+str(int(hashlib.sha256(str(package.resolve()).encode()).hexdigest()[:12],16))
    (package/'Cargo.toml').write_text('[package]\nname="delivery-k"\nversion="'+version+'"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copytree(scratch/'abi',package/'abi',dirs_exist_ok=True)
    (package/'lib.rs').write_text('#[path="abi/trust.rs"] pub mod trust;\n#[path="abi/startup.rs"] pub mod startup;\n')
    with (package/'build.rs').open('w') as f:
        print('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());',file=f)
        for lib in sorted(scratch.glob('lib*.a')):
            shutil.copy(lib,package)
            print('println!("cargo:rustc-link-lib=static='+lib.stem[3:]+'");',file=f)
        print('}',file=f)
    lock=tree/'Cargo.lock'
    s=lock.read_text()
    for name in ['delivery','trust']:
        src=name+'/Cargo.toml'
        path='delivery-k' if name=='delivery' else '../delivery/delivery-k'
        (tree/src).write_text((rust/src).read_text().replace('[dependencies]','[dependencies]\ndelivery-k={path="'+path+'"}'))
        i=s.index('dependencies = [',s.index('name = "exact-'+name+'"'))+len('dependencies = [')
        s=s[:i]+'\n "delivery-k",'+s[i:]
    lock.write_text(s+'\n[[package]]\nname = "delivery-k"\nversion = "'+version+'"\n')
    trust=rust/'trust/src'
    t=(trust/'lib.rs').read_text()
    p=(trust/'parse.rs').read_text()
    v=(trust/'verify.rs').read_text()
    api=t[:t.index('mod origin;')]+t[t.index('pub const ROOT_LIMIT'):t.index('impl Ed25519Verifier')]+t[t.index('/// Freshness policy'):]
    api+=p[p.index('#[derive'):p.index('fn malformed')]
    api+=v[v.index('#[derive'):v.index('fn check_domain_channel')]
    packet=(source/'oracle/trust_packet.rs').read_text()
    (tree/'trust/src/lib.rs').write_text(api+packet[packet.index('fn pins'):]+(source/'oracle/trust.rs').read_text())
    delivery=(rust/'delivery/src/lib.rs').read_text()
    i=delivery.index('{',delivery.index('    fn parse_checked('))
    j=delivery.index('\n    }',i)
    body=(source/'oracle/startup.py').read_text().split("'''")[1]
    (tree/'delivery/src/lib.rs').write_text(delivery[:i+1]+body+delivery[j:])

if __name__=='__main__':
    build(P(os.environ['CARGO_TARGET_DIR'])/'web-output')
