"""@ref LLP 0048.003#comparison-plan — author and portable schedules."""
from pathlib import Path
import sys
from measure import main
from results import preserve
from run import check, prepare

GROUPS = {'pairwise': 16, 'split': 16}


if __name__ == '__main__':
    work = Path(sys.argv[1]).resolve()
    work.mkdir()
    rev = sys.argv[3] if len(sys.argv)>3 else 'HEAD'
    check(work, prepare(work, rev), GROUPS, 'vector-words.json')
    main(work, Path(sys.argv[2]).resolve(), GROUPS)
    preserve(work/'pairs.csv', work/'vectors.csv')
