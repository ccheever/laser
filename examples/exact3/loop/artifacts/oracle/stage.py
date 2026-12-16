from pathlib import Path

def stage_process(folder):
    """Link the same process command entry as the shared graph."""
    src=Path('vendor/process')
    body=(src/'effects.lsrk').read_text()
    put=body[body.index('fn lo_process_put('):body.index('fn lo_process_dec(')]
    shell=(src/'commands.lsrk').read_text().split('@export_abi')[1]
    (folder/'process.lsrk').write_text('from "text.lsrk" import base_find\n'+put+'@export_abi'+shell)
