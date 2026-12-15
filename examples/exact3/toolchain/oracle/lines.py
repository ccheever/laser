"""Count handwritten harness and adapter source, without generated files or test data."""
from pathlib import Path
from collections import Counter

def counts():
    stats=Counter()
    for directory in ('oracle','storage/oracle','transport/oracle','signing/oracle','archive/oracle','origin/oracle','client/oracle','catalog/oracle','rotation/oracle','publish/oracle'):
        for f in Path(directory).rglob('*'):
            if not f.is_file() or f.suffix not in ('.py','.rs','.js','.sh','.lsrk'): continue
            adapter='adapter' in f.parts or f.name in {
                'admission.rs','admit_driver.rs','driver.rs','installer.rs','resolver.rs',
                'marker.rs','route.rs','http_driver.rs','walk.rs','tree.rs','overlay.py','transport_overlay.py','signing_overlay.py','archive_overlay.py','participants.rs','unpack.rs','origin_overlay.py','stage_driver.rs','scan_driver.rs','client_overlay.py','cache_driver.rs','exchange_driver.rs','catalog_overlay.py','anchor_driver.rs','publish_overlay.py','retention.rs','retention_driver.py','origin_driver.rs','pages_driver.rs','durable_driver.rs','headlog_driver.rs','held_driver.rs','staged_driver.rs','receipt_driver.rs','trustledger_driver.rs','signer_driver.rs','legs_driver.rs','guard_driver.rs','finish_driver.rs'}
            group=directory.split('/')[0] if '/' in directory else 'lead'
            stats[group,'adapter' if adapter else 'harness']+=len(f.read_bytes().splitlines())
    return stats

if __name__=='__main__':
    for k,v in sorted(counts().items()):print(*k,v)
