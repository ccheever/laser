drive=work/'drive.bin'
cargo('run','--example','drive','--','write',drive)
cargo('run','--example','drive','--','run',drive)
cargo('run','--example','schema')
cargo('run','--bin',package,'--','--held','--ticks','60','--hash')
