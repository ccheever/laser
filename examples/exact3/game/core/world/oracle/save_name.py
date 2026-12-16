"""Supply the capability comparison to World clients of Saves' parser."""
from pathlib import Path


def source():
    plan = (Path(__file__).resolve().parents[2]/'saves/plan.lsrk').read_text()
    marker = 'pub fn gc_saves_name('
    assert plan.count(marker) == 1
    start = plan.index(marker)
    return '\n' + plan[start+4:plan.index('\n\n',start)] + '\n'


if __name__ == '__main__':
    print(source(), end='')
