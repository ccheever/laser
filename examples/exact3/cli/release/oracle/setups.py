import shutil

def install(oracle,target):
    s=target.read_text()
    begin=s.index('/// ' + chr(96) + 'exact setup')
    target.write_text(s[:begin]+(oracle/'adapter/setup.rs').read_text()+'\n'+
        s[s.index('/// Emits one structured'):s.index('/// Refusal emitted when code signing')]+
        s[s.index('fn load_host_metadata_for_plan'):])

def compare(run,oracle,w,capture=False):
    rust=(run.tree/'cli/src/ops/release.rs').read_text()
    body=rust[rust.index('pub fn setup('):rust.index('/// Emits one structured')].strip()
    body=body.replace('pub fn setup(request: &Request)','fn stock(tag:&str,check:bool,bits:usize)')
    body=body.replace('current_target()', 'Target::parse(tag).unwrap_or(Target::MacArm64)').replace('request.flag("check")','check')
    body=body.replace('detect_host_env(platform)','''HostEnvironment {
        has_xcode: match platform {
            ReleasePlatform::Ios=>bits&1!=0,
            ReleasePlatform::Macos=>bits&2!=0,
            _=>false,
        },
        has_android_sdk:platform==ReleasePlatform::Android&&bits&4!=0,
        has_remote_ios_host:bits&8!=0,
        game_module:false
    }''')
    (w/'original_setup.rs').write_text(body)
    shutil.copy(oracle/'adapter/setup.rs',w)
    shutil.copy(oracle/'setup_cases.rs',w)
    run.link(w/'setup_cases.rs','setup_cases','-L','.','-lstatic=manual',crates=('exact_toolchain_api',))
    result=run.run(w/'setup_cases')
    if capture:(oracle/'setup.jsonl').write_text(result)
    assert (oracle/'setup.jsonl').read_bytes()==result.encode()
    run.report['setup_cases']=dict(answers=264,traces=256,live=2)
    assert len(result.splitlines())==520
    print(run.report['setup_cases'],flush=True)
