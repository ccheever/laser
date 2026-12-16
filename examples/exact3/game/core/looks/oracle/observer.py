"""Require Observer::since to forward both the K tag and its tick."""
from pathlib import Path
import os, subprocess

def check(game, work, rlib, deps):
    here = Path(__file__).parent
    original = (game/'core/src/restarts.rs').read_text()
    prefix, body = original.split('trait Observed', 1)
    probe = work/'observer'
    probe.mkdir()
    (probe/'main.rs').write_bytes((here/'observer.rs').read_bytes())
    (probe/'reference.rs').write_text('use crate::{Event, Restart, Tick};\ntrait Observed' +
        body.split('#[cfg(all(test, debug_assertions))]\nmod tests')[0])
    adapter = (here/'adapter/restarts.rs').read_text()
    counts = {}
    for shadow in (False, True):
        if shadow:
            # Audit seed c. Preserve the K call and all its writes, mirror
            # each event, then substitute the unmodified Rust query result.
            adapter = adapter.replace('Observer(Option<Box<Restarts>>);',
                'Observer(Option<Box<Restarts>>, crate::reference::Observer);')
            adapter = adapter.replace('let (op, arg) = match event {', '''
        self.1.event(match &event {
            Event::Begin(n) => Event::Begin(*n),
            Event::Clear(n) => Event::Clear(*n),
            Event::Restored(t) => Event::Restored(*t),
        });
        let (op, arg) = match event {''')
            adapter = adapter.replace('answer(tag,s[15])',
                'let _ = answer(tag,s[15]); self.1.since(since,serial)', 1)
        (probe/'observer.rs').write_text(prefix + adapter)
        exe = probe/('shadow' if shadow else 'candidate')
        subprocess.run(['rustc','--edition=2021',probe/'main.rs','--extern',
            f'exact_game_core={rlib}',*deps,'-Lnative='+str(work),'-lstatic=looks','-o',exe],
            cwd=game,env=dict(os.environ,LOOKS_ABI=str(work/'abi/looks.rs')),check=True)
        for mode in ('compare','challenge'):
            result = subprocess.run([exe,mode],capture_output=True,text=True)
            if shadow and mode == 'challenge':
                assert result.returncode == 101 and 'Observer::since ignored the binding result' in result.stderr, result
                counts['shadow_rejected'] = True
            else:
                result.check_returncode()
                n = int(result.stdout)
                assert n > 0
                counts[exe.name+'_'+mode] = n
    print('Observer::since',counts,flush=True)
    return counts
