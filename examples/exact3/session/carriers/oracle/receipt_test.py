"""Test cache invalidation without rebuilding a sample or changing source files."""
from unittest.mock import patch
import json
import sweep


def main():
    key = json.loads(sweep.DIRECTED.read_text())["inputs"]
    pin = key["compiler_pin"]
    # Test these against the exact archived program digest. The regular
    # check reconstructs that program and hashes it independently.
    def lookup(version):
        current = sweep.directed_inputs(version, "")
        current["sha256"] = key["sha256"]
        return sweep.directed(current)

    assert lookup(pin) is not None
    assert lookup("different compiler") is None
    digest = sweep.digest
    for name in key["files"]:
        def change(path):
            return "changed" if str(path)==name else digest(path)
        with patch.object(sweep, "digest", change):
            assert lookup(pin) is None, name
            if name == "channel.lsrk":
                assert sweep.verify(pin)["channel"]["status"]=="historical"
    print(len(key["files"]), "input changes and compiler change invalidated the directed result")


if __name__=="__main__":
    main()
