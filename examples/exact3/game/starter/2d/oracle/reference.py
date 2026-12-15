# Compare the actual programs, including the drive's two restart modes.
def programs():
    drive=work/'drive.bin'
    def example(*cmd):
        return cargo('run','--quiet',*cmd).strip()
    example('--example','drive','--','write',drive)
    histories=[example('--example','drive','--',mode,drive) for mode in ('run','loaded','restarted')]
    assert len(set(histories))==1 and len(histories[0].splitlines())==2
    schema=example('--example','schema')
    held=example('--bin',package,'--','--held','--ticks','60','--hash')
    return dict(pins=histories[0].splitlines(), held=held,
                schema_sha256=hashlib.sha256(schema.encode()).hexdigest(),
                drive_sha256=hashlib.sha256(drive.read_bytes()).hexdigest())

expected=programs()
