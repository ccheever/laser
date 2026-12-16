"""Measure a duplicate band-end column in a disposable benchmark only."""
from pathlib import Path


def adapt(work, boxes):
    with (work/'unit.lsrk').open('a') as unit:
        unit.write('\n'+Path(__file__).with_suffix('.lsrk').read_text())
    boxes = boxes.replace('first: Band,','first: Band,\n    ends: Vec<u32>,')
    boxes = boxes.replace('chunk.rest.clear();','chunk.rest.clear();\n        chunk.ends.clear();')
    boxes = boxes.replace('current.end = action as u32;', '''current.end = action as u32;
            if action >> 32 <= 2 {
                chunk.ends.push(current.end);
            } else {
                *chunk.ends.last_mut().unwrap() = current.end;
            }''')
    boxes = boxes.replace('let mut end = 0;', '').replace('let count = 1 + chunk.rest.len() as u32;', '')
    boxes = boxes.replace('k::rc_spatial_plan(&mut state, a, b, offset, count, end)',
                          'k::rc_trial_plan(&mut state, a, b, offset, &chunk.ends)')
    boxes = boxes[:boxes.index('                    1 | 2 =>')] + boxes[boxes.index('                    3 =>'):]
    return boxes.replace('+ boxes.dirty.capacity()*4;', '+ boxes.dirty.capacity()*4 + boxes.chunks[0].ends.capacity()*4;')
