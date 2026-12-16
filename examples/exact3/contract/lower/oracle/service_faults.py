"""Run typed store boundaries in an isolated copy with failed arena pushes."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

oracle=Path(__file__).resolve().parent


def check_faults(root, name):
    service, count = {'occurrences': ('occ', 7), 'typed': ('typed', 6), 'functions': ('fn', 2),
                      'bindings': ('bind', 3), 'theme': ('theme', 3), 'design': ('design', 3),
                      'classes': ('classes', 3), 'expansion': ('expansion', 3),
                      'cli_plan': ('cli_plan', 2), 'cli_rows': ('cli_rows', 3), 'cli_params': ('cli_params', 2),
                      'cli_sites': ('cli_sites', 2), 'cli_app': ('cli_app', 2), 'views': ('view', 3), 'locals': ('locals', 3),
                      'element_scope': ('element_scope', 1), 'host_rows': ('host_rows', 1),
                      'origin_job': ('origin_job', 3),
                      'dataset_writer': ('dataset_writer', 3),
                      'hints': ('hints', 1), 'scale_batch': ('scale_batch', 2), 'frame_names': ('frame_names', 2),
                      'timing_sites': ('timing_sites', 3), 'atom_rows': ('atom_rows', 3), 'vocabulary_job': ('vocabulary_job', 1),
                      'guard_names': ('guard_names', 2),
                      'collection_args': ('collection_args', 1), 'messages': ('messages', 1), 'font_store': ('font_store', 7), 'filters': ('filters', 2),
                      'checked_job': ('checked', 7), 'scans': ('scan', 3), 'style_check': ('style_check', 3),
                      'scope_walk': ('walk', 3), 'facts': ('facts', 10), 'syntax_index': ('syntax', 3),
                      'anatomy_store': ('parts', 3), 'role_store': ('roles', 2), 'source_map': ('source_map', 2),
                      'publication': ('publication', 3), 'admission': ('admission', 1), 'row_check': ('row_check', 4), 'equality': ('equality', 2),
                      'component_names': ('component_names', 1), 'asset_windows': ('asset_windows', 1),
                      'asset_catalog': ('asset_catalog', 2), 'asset_read': ('asset_read', 1),
                      'route_lower': ('route_lower', 1), 'term_emit': ('term_emit', 1),
                      'thunk_index': ('thunk_index', 1), 'param_folded': ('param_folded', 1), 'file_tokens': ('file_tokens', 1),
                      'element_attrs': ('element_attrs', 1), 'pool': ('pool', 1), 'param_visit': ('param_visit', 1),
                      'fold_sources': ('fold_sources', 1), 'param_ranges': ('param_ranges', 1), 'cli_result': ('cli_result', 3)}[name]
    with tempfile.TemporaryDirectory(dir=root) as folder:
        work=Path(folder)
        for part in ('occurrences', 'typed', 'expressions', 'types', 'functions', 'table', 'bindings', 'theme', 'forma_types',
                     'design', 'params', 'classes', 'expansion', 'lower_ops', 'cli_plan', 'rows_ops', 'cli_rows',
                     'params_ops', 'cli_params', 'cli_app', 'cli_sites', 'sites_ops', 'fields', 'views', 'locals', 'messages', 'text', 'font_store',
                     'filters', 'inherit_ops', 'checked_job', 'scans', 'scan_ops', 'style_check', 'style_ops',
                     'lexical', 'scope_walk', 'checked', 'checked_shapes', 'inferred', 'ternaries', 'facts',
                     'document', 'syntax_index', 'syntax_index_test', 'anatomy_ops', 'anatomy_store', 'role_store', 'role_ops', 'source_map', 'origin_ops', 'publication', 'publish_ops',
                     'records', 'builder', 'tables', 'rows', 'admission', 'row_check', 'row_ops', 'equality', 'equality_ops',
                     'component_names', 'component_name_ops', 'asset_windows', 'asset_catalog', 'asset_read', 'asset_ops',
                     'route_lower', 'route_ops', 'term_emit', 'term_emit_ops', 'param_ranges', 'cli_result', 'cli_result_test',
                     'collection_args', 'collection_ops', 'element_scope', 'element_ops', 'host_rows', 'host_ops', 'origin_job', 'origin_job_ops',
                     'dataset_writer', 'dataset_ops', 'dataset_plan', 'hints', 'hint_ops', 'scale_batch', 'scale_ops', 'motion_name_ops', 'frame_names', 'timing_ops', 'timing_sites', 'timing_sites_test', 'atom_rows', 'atom_rows_test', 'atom_ops',
                     'vocabulary_job', 'vocabulary_job_test', 'vocabulary_ops',
                     'guard_names', 'guard_names_test', 'guard_ops',
                     'element_attrs', 'element_attrs_test', 'pool', 'param_visit', 'param_visit_test', 'rewrite_ops',
                     'file_tokens', 'token_ops', 'param_folded', 'folding', 'checksum', 'fold_ops', 'fold_sources', 'expanded', 'syntax_equality', 'thunk_ops', 'thunk_index', 'thunk_index_test'):
            path=root/(part+'.lsrk')
            if path.exists():
                shutil.copyfile(path,work/path.name)
        # Collection publication allocates only in the shared message store.
        source=work/('messages.lsrk' if name=='collection_args' else name+'.lsrk')
        body=source.read_text()
        # Substitute only the reported length or allocation result. The
        # response, cursor changes and rollback are the production logic.
        if service=='fold_sources':
            changes=[('return rows.push(ClFoldSource(', 'return span!=42 and rows.push(ClFoldSource(')]
        elif service=='cli_result':
            changes=[('if not labels.push(name[i]):','if i==2 or not labels.push(name[i]):')]
        elif service=='param_ranges':
            changes=[('or not values.push(ClParamValue(', 'or handle==42 or not values.push(ClParamValue('),
                     ('if lines.push(line):','if index!=42 and lines.push(line):'),
                     ('or not errors.push(row):','or message==42 or not errors.push(row):')]
        elif service=='term_emit':
            changes=[('if not cells.push(m[site+2]):','if generation==41 or not cells.push(m[site+2]):'),
                     ('or not cells.push(m[site+3])):', 'or generation==42 or not cells.push(m[site+3])):'),
                     ('return findings.push(ClTermFinding(', 'return generation!=43 and findings.push(ClTermFinding(')]
        elif service=='route_lower':
            changes=[('if not parts.push(piece):', 'if generation==42 or not parts.push(piece):')]
        elif service=='asset_read':
            changes=[('or not pages.push(page):', 'or reply.data==42 or not pages.push(page):')]
        elif service=='asset_catalog':
            changes=[('if not names.push(name):','if name==42 or not names.push(name):'),
                     ('or not used.push(row.name):','or row.name==42 or not used.push(row.name):'),
                     ('or not refused.push(name):','or name==42 or not refused.push(name):')]
        elif service=='component_names':
            changes=[('if not rows.push(ClComponentName(', 'if generation==42 or not rows.push(ClComponentName(')]
        elif service=='element_scope':
            changes=[('if not frames.push(frame):','if (generation==42 and id==1) or not frames.push(frame):')]
        elif service=='param_visit':
            changes=[('if not parts.push(part):','if (lease.generation==41 and parts.len==1) or not parts.push(part):'),
                     ('if not issues.push(ClParamIssue(', 'if (generation==42 and issues.len==2) or not issues.push(ClParamIssue(')]
        elif service=='pool':
            changes=[('if not bytes.push(word[i]):','if (generation==41 and i==1) or not bytes.push(word[i]):'),
                     ('if not spans.push(0):','if (generation==42 and word.len>1 and i==1) or not spans.push(0):'),
                     # Test the last full metadata row without allocating 16 GiB.
                     # Stop before touching its virtual address. A cycle that
                     # reaches the back edge would otherwise hang a mutant.
                     ('let row=spans.len','var row=spans.len\n  if generation==43: row=4294967290\n  if generation==44: row=4294967291'),
                     ('  for i in 0..<word.len:\n    if (generation==41','  if generation==43 or generation==44: return 23\n  for i in 0..<word.len:\n    if (generation==41'),
                     ('    link=next','    if next==link: return 23\n    link=next')]
        elif service=='element_attrs':
            changes=[('if not rows.push(ClElementAttr(', 'if (lease.generation==41 and rows.len==1) or not rows.push(ClElementAttr('),
                     ('or not fallbacks.push(ClAttrFallback(', 'or (lease.generation==42 and i==1) or not fallbacks.push(ClAttrFallback('),
                     ('or not dst.push(item)', 'or (lease.generation==43 and i==2) or not dst.push(item)')]
        elif service=='file_tokens':
            changes=[('if not data.push(dst[i]):','if (generation==41 and i==2) or not data.push(dst[i]):'),
                     ('if not cl_design_publish(', 'if generation==42 or not cl_design_publish(')]
        elif service=='timing_sites':
            changes=[('not pending.push(token)', '(offsets.len==4 or not pending.push(token))'),
                     ('if not names.push(pending.at(i)):', 'if span==41 or not names.push(pending.at(i)):'),
                     ('return sites.push(site)', 'return span!=42 and sites.push(site)')]
        elif service=='guard_names':
            # Reuse the parsed source vector with independently stale
            # lease fields. Leave its backing rows and text unchanged.
            fixture=work/'guard_names_test.lsrk'
            sample=fixture.read_text()
            marker='  var work: FixedArray[u64,2304]=fixed_new()'
            assert sample.count(marker)==1
            sample=sample.replace(marker, '  if mode==13: lease.root=117\n'
                                  '  if mode==14: lease.edges=34\n'
                                  '  if mode==15: lease.bytes=59\n'+marker)
            sample=sample.replace('mode>=4 and mode<12:', '(mode>=4 and mode<12) or mode>=13:')
            fixture.write_text(sample.replace('or limit<1024:', 'or limit<1024 or limit==2303:'))
            # Poison the normalizer after it allocated the list. A
            # nonzero partial list must never become the caller's result.
            point='  let found=cs_guard_root_resources(edit a: work, file:, cond: expr)'
            changes=[(point,point+'\n  if work.len==2303: work[0]=0')]
        elif service=='vocabulary_job':
            changes=[('or not diagnostics.push(messages[i]):', 'or messages[i]==42 or not diagnostics.push(messages[i]):')]
        elif service=='atom_rows':
            changes=[('if not measures.push(row):', 'if job.span==42 or not measures.push(row):')]
        elif service=='scale_batch':
            changes=[('if not values.push(', 'if item.span==42 or not values.push(')]
        elif service=='hints':
            # Corrupt one well-formed response at a time in the private copy.
            changes=[('  let request=payload.take(fields[1])',
                      '  if span[0]==41: fields[2]=0\n  if span[0]==42: fields[3]=0\n  let request=payload.take(fields[1])'),
                     ('  let n=cl_lint_unknown_tag(', '  var n=cl_lint_unknown_tag('),
                     ('  let m=cl_lint_unknown_attr(', '  var m=cl_lint_unknown_attr('),
                     ('      let count=as_u32(result)', '      var count=as_u32(result)\n      if dst.len==41: count=42'),
                     ('  let first=tag.take(n)', '  if span[0]==43: n=0\n  if span[0]==44: m=0\n  let first=tag.take(n)')]
        elif service in ('equality','asset_windows','param_folded','frame_names','host_rows','origin_job','dataset_writer'):
            changes=[]
        elif service=='row_check':
            changes=[('if not broken.push(', 'if state.error==42 or not broken.push(')]
        elif service=='admission':
            changes=[('if not input.push(', 'if (id==42 and i==1) or not input.push('),
                     ('if not items.push(item):', 'if item.id==42 or not items.push(item):')]
        elif service=='publication':
            changes=[('if not rows.push(item):', 'if item.derive==42 or not rows.push(item):')]
        elif service=='roles':
            changes=[('if not data.push(dst[i]):', 'if (span==41 and i==start+1) or not data.push(dst[i]):'),
                     ('if not roles.push(row):', 'if span==42 or not roles.push(row):'),
                     ('let first=data.len', 'var first=data.len\n  if span==43: first=4294967291\n  if span==44: first=4294967290')]
        elif service=='parts':
            changes=[('return parts.push(ClControlPart(', 'return mark!=42 and parts.push(ClControlPart('),
                     ('or not chains.push(ClSlotChain(', 'or component==42 or not chains.push(ClSlotChain(')]
        elif service=='syntax':
            changes=[('if not uses.push(item):', 'if (generation==42 and uses.len==1) or not uses.push(item):')]
        elif service=='walk':
            changes=[('if not stack.push(ClWalkFrame(', 'if walk.generation==42 or not stack.push(ClWalkFrame(')]
        elif service=='scan':
            changes=[('if not rows.push(ClRetainedScan(', 'if bound==42 or not rows.push(ClRetainedScan(')]
        elif service=='checked':
            changes=[('if not regions.push(region):', 'if owner_id==42 or not regions.push(region):')]
        elif service=='font_store':
            changes=[('or not values.push(value)', 'or (name==41 and i==1) or not values.push(value)'),
                     ('if not rows.push(ClMeasure(', 'if name==42 or not rows.push(ClMeasure('),
                     ('or not faces.push(', 'or (name==41 and i==1) or not faces.push('),
                     ('if not stacks.push(', 'if name==42 or not stacks.push(')]
        elif service in ('messages','collection_args'):
            changes=[('if not data.push(text[i]):', 'if text[i]==42 or not data.push(text[i]):'),
                     ('if rows.push(ClMessage(', 'if origin!=42 and rows.push(ClMessage('),
                     ('let start=data.len', 'var start=data.len\n  if origin==43: start=4294967293\n  if origin==44: start=4294967290')]
        elif service=='locals':
            changes=[('or not names.push(ClLocalName(', 'or (scope==41 and i==1) or not names.push(ClLocalName('),
                     ('if not frames.push(frame):','if scope==42 or not frames.push(frame):')]
        elif service=='view':
            changes=[('if not rows.push(row):','if source==42 or not rows.push(row):')]
        elif service=='cli_sites':
            changes=[('if not nodes.push(ClCliNode(', 'if site.instance==42 or not nodes.push(ClCliNode('),
                     ('if not styles.push(ClCliStyle(', 'if row==42 or not styles.push(ClCliStyle('),
                     ('if not links.push(ClCliLink(', 'if kind==2 or not links.push(ClCliLink(')]
        elif service=='cli_rows':
            changes=[('if not places.push(ClCliPlace(', 'if attr==42 or not places.push(ClCliPlace(')]
        elif service=='expansion':
            changes=[('if not rows.push(link):','if original==42 or not rows.push(link):')]
        elif service=='classes':
            changes=[('or not attrs.push(input[i]):','or input[i]==42 or not attrs.push(input[i]):'),
                     ('if not sources.push(row):','if declaration==42 or not sources.push(row):'),
                     ('return slots.push(id)','return id!=1 and slots.push(id)')]
        elif service=='design':
            changes=[('if not cache.push(row):','if names==42 or not cache.push(row):'),
                     ('if not designs.push(candidate):','if params==42 or not designs.push(candidate):')]
        elif service=='theme':
            changes=[('if not values.push(tuples.len):','if name==41 or not values.push(tuples.len):'),
                     ('or not values.push(tuples[i]):','or (name==42 and i==1) or not values.push(tuples[i]):'),
                     ('if not rows.push(row):','if name==43 or not rows.push(row):')]
        elif service in ('thunk_index','bind','cli_plan','cli_params','cli_app','filters','style_check','facts','source_map'):
            # These operations take explicit output limits.
            changes=[]
        elif service=='occ':
            changes=[
                ('let id=rows.len','var id=rows.len\n  if node==1001: id=4294967295\n  if node==1002: id=4294967294'),
                ('if not rows.push(row):','if node==1003 or not rows.push(row):')]
        elif service=='fn':
            changes=[('if not rows.push(row):','if declaration==42 or not rows.push(row):')]
        else:
            changes=[('if not bytes.push(code[i]):','if (type_id==41 and i==1) or not bytes.push(code[i]):'),
                     ('if not bodies.push(row):','if type_id==42 or not bodies.push(row):')]
        for old,new in changes:
            assert body.count(old)==(2 if service=='cli_rows' else 1)
            body=body.replace(old,new)
        source.write_text(body)
        shutil.copyfile(oracle/(name+'_faults.lsrk'),work/'faults.lsrk')
        subprocess.run([os.environ['LASER'],'build','faults.lsrk','--target=wasm32','--dev','--lean',
                        '--wasm-export',f'laser_cl_{service}_guard',
                        '--wasm-export',f'laser_cl_{service}_capacity'],cwd=work,check=True)
        subprocess.run(['node',oracle/'service_faults.js',service,str(count)],cwd=work,check=True)


if __name__=='__main__':
    check_faults(Path.cwd(), sys.argv[1])
