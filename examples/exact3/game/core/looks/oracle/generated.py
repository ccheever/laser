import os, subprocess
from pathlib import Path

def check(game, work, rlib, deps):
    here=Path(__file__).parent
    (work/'reader_game.rs').write_bytes((game/'core/tests/publications.rs').read_bytes())
    original=(game/'core/src/publish.rs').read_text()
    start=original.index('fn publication_limit(')
    stop=original.index('#[derive(Clone, Debug, PartialEq, Eq)]\npub(crate) struct Published',start)
    (work/'original_limit.rs').write_text(original[start:stop])
    (work/'adapter_limit.rs').write_bytes((here/'adapter/limit.rs').read_bytes())
    (work/'borrowed.rs').write_text((here/'adapter/names.rs').read_text().split('impl crate::Looks')[0])
    subprocess.run(['rustc','--edition=2021','-O','-Coverflow-checks=yes',here/'generated.rs',
        '--extern',f'exact_game_core={rlib}',*deps,'-Lnative='+str(work),'-lstatic=looks','-o',work/'generated'],
        check=True,cwd=game,env=dict(os.environ,CARGO_PKG_NAME='exact-game-core',LOOKS_ABI=str(work/'abi/looks.rs'),LOOKS_WORK=str(work)))
    n,accepted,length,lookups,probes=map(int,subprocess.check_output([work/'generated'],text=True).split())
    assert n>=1_000_000 and 0<accepted<n
    assert length>2**32 and lookups and probes>lookups
    result=dict(wide_names=dict(bytes=length,lookups=lookups,probes=probes),seed=3861,per_entry=n,entries=['gc_publish_limit','gc_owner_ordered_ordinal',
        'gc_publish_names_insert','gc_publish_names_get','gc_publish_names_remove','gc_looks_name_op (invalid UTF-8)',
        'gc_looks_directory_step insert','gc_looks_directory_step get','gc_looks_directory_step remove',
        'gc_looks_log_probe read','gc_looks_log_probe expire','gc_looks_advance','gc_looks_cursor','Curve::ease','Track::at','Track::at_fraction','gc_looks_mix u8, Quat, Pose','gc_looks_until','gc_looks_encode','gc_looks_decode','gc_looks_shape_equal','gc_looks_diagnostic'],
        accepted_payloads=accepted,refused_payloads=n-accepted)
    print(result,flush=True)
    return result
