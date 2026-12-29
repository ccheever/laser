"""Without the checker only plain turns ship. A test that compares fast loops with plain ones then agrees with everything, so it asks this first."""
import sys
from pathlib import Path


def there():
    if not (Path(__file__).resolve().parent.parent / "blocks/.lake/build/bin/blocks").exists():
        sys.exit("the checker is not built, so this would only compare plain turns with themselves. Run `lake build` in blocks")
