from pathlib import Path

def read(name):
    # A dot represents an empty final field. All actual final values
    # in these two tables are hex digits or newline-free digest text.
    return Path('oracle',name).read_text().replace('\t.\n','\t\n')
