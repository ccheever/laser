"""Use the state group's constructor in a standalone sibling graph."""
from pathlib import Path


def source():
    code = Path('state/state.lsrk').read_text()
    start = code.index('fn ce_publication_new(')
    return code[start:code.index('\n\n', start)] + '\n'


def sibling():
    return 'from "types.lsrk" import CePublicationState\n\npub ' + source()


def drain():
    code = Path('publish/publisher.lsrk').read_text()
    start = code.index('fn ce_publish_drain(')
    return code[start:code.index('\n//', start)] + '\n'
