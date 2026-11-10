"""b1 artifacts are separate from all b0 results and fixture files."""
from pathlib import Path
from protocol import HERE, ROOT, STAGE, TILE, run, locked

B1 = Path.home() / 'projects/laser-lanes/_src/b1'
RESULTS = HERE / 'results/b1'
FIXTURES = B1 / 'fixtures'
EXPORTS = B1 / 'exports'
CAPTURE = B1 / 'capture'
PYTHON = TILE / '.venv/bin/python'
