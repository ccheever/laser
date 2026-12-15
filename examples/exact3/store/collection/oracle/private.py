"""Compile private pure functions verbatim with their original dependency types."""
def generate(ex):
    src=ex.parent/'src'
    def section(name,start,stop=None):
        text=(src/(name+'.rs')).read_text()
        pos=text.index(start)
        return text[pos:] if stop is None else text[pos:text.index(stop,pos)]
    text='''use exact_collection_api::*;
use exact_collection_api::origin::*;
use super::vector;
'''
    text+=section('coverage','#[derive(Clone, Copy)]','#[derive(Clone)]')
    text+=section('window/run','const ROW_CAP','const LEAD')
    text+=section('window/run','fn trim(')
    text+=section('origin/records','pub(super) fn encode_head','pub(super) fn catalog')
    text+=section('origin/records','fn shape_reads_whole','/// What a point')
    text+=section('served_page','const PAGED_HEAD','#[inline')
    text+=section('served_page','fn paged_head','/// A whole-collection')
    (ex/'private.inc').write_text(text+open('oracle/private.rs').read())
