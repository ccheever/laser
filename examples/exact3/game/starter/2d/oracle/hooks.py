# Saved-marker profiles and the shipped programs exercise sites the crate's
# own tests do not reach.
def hook_profiles(variant):
    shutil.copyfile(oracle/'profiles.rs',crate/'tests/port_profiles.rs')
    flag='profile.release.package.'+package+'.overflow-checks=false'
    profile={'debug':[],'release':['--release'],'wrap':['--release','--config',flag]}[variant]
    env['PORT_OVERFLOW']=variant
    try:
        return _try('--test','port_profiles',*profile)
    finally:
        del env['PORT_OVERFLOW']
        (crate/'tests/port_profiles.rs').unlink()

def hook_programs():
    # `expected` holds the unmodified Rust programs' outputs (reference.py).
    try:
        got=programs()
    except RuntimeError as e:
        if 'could not compile' in str(e) or 'error[E' in str(e): raise
        return ['program exited with failure: '+str(e).strip().splitlines()[-1][:160]]
    return [key for key in expected if got.get(key)!=expected[key]]

def hook_webgame():
    return webgame()
