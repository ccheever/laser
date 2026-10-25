#!/usr/bin/env python3
"""Deterministic public stress cases; generated files remain under raw/.

@ref LLP 0002.003#36-benchmark-discipline — additional validation does not unseal held-out inputs.
"""
import random

import image


def main():
    destination = image.RAW / 'adversarial/dev'
    destination.mkdir(parents=True, exist_ok=True)
    cases = []
    for prefix in ['', ' ', '\t', 'a\n  ']:
        for n in range(66):
            word = ('abc_DEF-ghi012_'*6)[:n]
            cases.append(prefix+word+'\n')
    for suffix in ['', '-', '-a', '-0', '--', 'é', '\u2003', '// tail', '\r\n', '\t']:
        for n in [1, 15, 16, 17, 31, 32, 33]:
            cases.append('a'*n+suffix+'\n')
    for number in ['0', '1e309', '1e308', '1e-9999999', '9'*310, '0.'+'0'*400+'1e9999999',
                   '17976931348623157e292', '17976931348623159e292', '1.2e+', '1e655360', '0000001.00']:
        cases.append('a '+number+'\n')
    for text in ['', '\n', '(', ')', '[', ']', '{', '}', '`a${x}`', '"a\\n"',
                 '// comment', 'a\n b\n  c\na', '\u00a0', '\u2028', '\u3000', '\0']:
        cases.append(text)
    rng = random.Random(0x5344)
    alphabet = 'abcXYZ_012-+*/.():[]{}<> \'"`\n\t\r'+'é中\u2003'
    for _ in range(64):
        cases.append(''.join(rng.choice(alphabet) for _ in range(rng.randrange(1, 1024))))
    for i, text in enumerate(cases):
        (destination / f'{i:04}.exact').write_text(text)
    print(f'{len(cases)} deterministic UTF-8 stress cases in {destination}')


if __name__ == '__main__':
    main()
