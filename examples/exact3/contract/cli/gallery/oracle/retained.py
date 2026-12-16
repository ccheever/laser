"""Validate the identity of a completed mutation sweep before reusing it."""
import json
from group_runner import evidence, work, oracle, repo, audit


def checked_audit(module):
    cached=work/(module+'-audit.json')
    if cached.exists():
        old=json.loads(cached.read_text())
        # The runner hashes imports from its staged directory. Hash the
        # next staged inputs now so a change triggers a real sweep.
        import samples
        import shlex
        from group_runner import clean
        test=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
              'exec "$LASER" test '+module+'_test.lsrk')
        args=['kmutate',module+'.lsrk','--root','.', '--jobs','2','--max','40',
              '--seed','1','--timeout','180','--out',work/(module+'-audit.tsv'),'--run',test]
        current=samples.inputs(module,work,oracle,clean(shlex.join(map(str,args))))
        if old['inputs']!=current:
            cached.unlink()
    audit(module)
    data=evidence['rungs']['2'][-1]
    assert not data.get('current_inputs_sha256'), 'updated dependency needs a fresh mutation run'
