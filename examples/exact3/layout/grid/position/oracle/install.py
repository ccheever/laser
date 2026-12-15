from pathlib import Path

def source():
    return '\n'.join(Path('position/oracle',name).read_text() for name in ('adapter/position.rs','inputs.rs'))

def install(grid):
    (grid/'src/position.rs').write_text(source())
