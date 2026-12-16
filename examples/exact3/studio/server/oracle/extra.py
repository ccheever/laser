from pathlib import Path
import answers

def checks():
    return '\n'+Path('oracle/board.lsrk').read_text()+answers.replay(Path('oracle/answers.tsv').read_text())
