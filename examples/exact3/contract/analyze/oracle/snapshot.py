"""Authenticate standalone archives and compare actual files in a checkout."""
import hashlib

expected = {
    "fields.lsrk": "05063c8d6ec91a38418759f5bcba48064cafaa9627c9fd4c8435560f88aba581",
    "number.lsrk": "19fd12c61a34c726c50edc41fd13807c99934d4a04789f03fcfea35446cfbbee",
    "radix.lsrk": "51ee41282c02c0a3dd071fbb325107000222a7f1e57ded1d041cedb8ce88e76a",
    "text.lsrk": "dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866",
}

def verify(base, published):
    origin = (base/'SNAPSHOT').read_text().strip()
    assert origin.isdigit() and {p.name for p in base.rglob('*.lsrk')} == set(expected)
    latest = None
    if published.exists():
        latest = max((p for p in published.iterdir() if p.is_dir() and p.name.isdigit()),
                     key=lambda p: int(p.name))
    for name, digest in expected.items():
        data = (base/name).read_bytes()
        assert hashlib.sha256(data).hexdigest() == digest, name
        if latest:
            assert data == (latest/name).read_bytes(), f'refresh vendor/base/{name} from {latest.name}'
        print(name, 'matches base snapshot', latest.name if latest else origin, flush=True)
    return latest.name if latest else origin
