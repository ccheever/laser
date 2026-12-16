"""Seed early returns in the generated, scratch-only bindings."""
from pathlib import Path
import json, os, re, subprocess, sys
if len(sys.argv)==1:
    names={'exact_game_'+n for n in ('store','data','math','derive','durable')}
    with open('externs','w') as f:
        for line in open('../cargo.jsonl'):
            j=json.loads(line)
            name=j.get('target',{}).get('name')
            if name in names and j.get('filenames'):
                print('--extern='+name+'='+j['filenames'][0],file=f)
    def enter(m):
        # A submitted job returns a slot, since zero asks the host to grow
        # and retry. Invalidation returns its input state unchanged.
        value={
            'gc_autosave_tracker_invalidate_history':'*t',
            'gc_autosave_tracker_is_uncertain':'true',
            'gc_autosave_tracker_reclaim_owed':'true',
            'gc_autosave_delta_spans_encoded':'1',
            'gc_autosave_delta_rows_encoded':'1',
            'gc_background_saver_spawn':'1',
            'gc_archives_publish':'3',
        }.get(m[1],'Default::default()')
        if m[1].startswith('gc_background_saver_submit_'): value='13'
        return m[0]+'''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("SKIP_ENTRY").as_deref()==Ok("'''+m[1]+'''")) {
        eprintln!("skipped '''+m[1]+'''");
        return Ok('''+value+''');
    }
'''
    src=Path(os.environ['GC_ABI']).read_text()
    Path('controls.rs').write_text(re.sub(r'^pub fn (gc_\w+)\(.*? -> Result<.*?> \{',enter,src,flags=re.M))
    # Skip open before its caller-provided type is dispatched. A false
    # boolean alone would still load an ordinary snapshot successfully.
    p=Path('integrated/game/core/src/save/frozen.rs')
    pat='pub fn open<G: Game>(&self) -> Result<Sim, LoadError> {'
    assert pat in p.read_text()
    p.write_text(p.read_text().replace(pat,pat+"""
        if std::env::var("SKIP_ENTRY").as_deref()==Ok("gc_frozen_snapshot_open") {
            eprintln!("skipped gc_frozen_snapshot_open");
            return Err(LoadError::NotASave);
        }
"""))
    sys.exit(0)
expected=Path('exact_game_core.log').read_bytes()
skips=[
    'archives_capture','archives_group','archives_part','archives_metadata','archives_publish','archives_prefix','archives_name','archives_start','archives_loaded','autosave_error_message','archives_small','archives_write',
    'archives_decode','assemble_autosave','compact_save','frozen_snapshot_to_save_bytes','sim_freeze',
    'sim_freeze_with_content','frozen_snapshot_identity','frozen_snapshot_tick',
    'frozen_snapshot_uncompressed_bytes','frozen_snapshot_supplied_content',
    'frozen_snapshot_open_with_content','autosave_tracker_new',
    'autosave_tracker_open','autosave_tracker_adopt_loaded_sim',
    'autosave_tracker_invalidate_history','autosave_tracker_capture_delta',
    'autosave_tracker_commit','archives_begin','archives_plan',
    'autosave_delta_captured_revision','autosave_delta_spans_encoded',
    'autosave_delta_rows_encoded','autosave_tracker_is_uncertain',
    'autosave_tracker_reclaim_owed','frozen_snapshot_open',
    'archives_effect','archives_opening','archives_opened','archives_freezing','archives_pinned','background_saver_spawn','background_saver_submit_keep',
    'background_saver_submit_put_raw','background_saver_submit_update',
    'background_saver_submit_drop','background_saver_poll_status','background_saver_flush',
]
for name in skips:
    entry='gc_'+name
    try:
        r=subprocess.run(['./run-backend'],env={**os.environ,'SKIP_ENTRY':entry},capture_output=True,timeout=60)
    except subprocess.TimeoutExpired:
        print(entry,'hung-60s','refused')
        continue
    assert ('skipped '+entry).encode() in r.stderr,entry
    assert r.returncode or r.stdout!=expected,entry
    print(entry,'refused')
