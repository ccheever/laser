"""Exercise both writer orders and reject diverging decimal providers."""
import re
from unittest.mock import patch

import combined


def check():
    names = ["NumWidth", "NumDecimal", "num_read_decimal", "num_exact", "NumDigits"]
    for groups in [["canvas"], ["selection","canvas"], ["canvas","selection"]]:
        source, _ = combined.graph(groups)
        for name in names:
            count = len(re.findall(r"^(?:pub )?(?:record|fn) " + name + r"\b", source, re.M))
            assert count == 1, (groups, name, count)
    original = combined.declarations
    for name, before, after in [("decimal", "start: u32", "bogus: u32"),
                                ("records", "bits: u64", "bits: u32")]:
        def changed(path, text):
            code = original(path, text)
            if path == combined.ROOT / "canvas/vendor/num" / (name + ".lsrk"):
                assert before in code
                return code.replace(before, after, 1)
            return code
        with patch.object(combined, "declarations", changed):
            try:
                combined.graph(["selection","canvas"])
            except ValueError as error:
                assert "conflicting number declarations" in str(error)
            else:
                raise AssertionError("accepted different " + name + " provider")
    print("Three number joins passed and two conflicting providers were refused")


if __name__ == "__main__":
    check()
