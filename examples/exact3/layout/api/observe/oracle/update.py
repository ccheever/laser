from vectors import *
rows=save_vectors((OUT/'observed.txt').read_text())
path=ROOT/'oracle/rows.txt'
assert set(path.read_text().splitlines())<=set(rows.splitlines())
path.write_text(rows)
