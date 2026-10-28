from pathlib import Path
import json
frames=json.loads(Path('raw/clean/analysis.json').read_text())['contexts']
parts=[(c,i) for c,f in enumerate(frames) for i in range((f['stop']-f['entry']+63)//64)]
head='-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.\nset_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n'
for first in range(0,len(parts),16):
 g=first//16
 lines=['import SClean.RowCoverage','','namespace SClean.RowCoverageParts',head]
 for c,i in parts[first:first+16]: lines.append(f'theorem frame{c:02}_chunk{i:02} : RowCoverage.frameChunk {c} {i} = true := by decide +kernel')
 lines+=['','end SClean.RowCoverageParts',''];Path(f'SClean/RowCoverageParts{g:02}.lean').write_text('\n'.join(lines))
for g in range(3):
 selected=range(g*8,min((g+1)*8,len(frames)))
 groups=sorted({n//16 for n,(c,i) in enumerate(parts) if c in selected})
 lines=[f'import SClean.RowCoverageParts{part:02}' for part in groups]+['','namespace SClean.RowCoverageFacts',head]
 for c in selected:
  n=(frames[c]['stop']-frames[c]['entry']+63)//64
  lines +=[f'theorem frame_{c:02} : RowCoverage.frameShape {c} = true := by',f'  apply RowCoverage.of_chunks {c} (by decide +kernel)', '  intro chunk bound',f'  have actual : chunk < {n} := bound']
  if n==1: lines +=['  have same : chunk = 0 := by omega','  subst chunk',f'  exact RowCoverageParts.frame{c:02}_chunk00']
  else:
   lines +=['  have choices : '+' ∨ '.join(f'chunk = {i}' for i in range(n))+' := by omega','  rcases choices with '+' | '.join(f'h{i}' for i in range(n))]
   for i in range(n):lines+=['  · subst chunk',f'    exact RowCoverageParts.frame{c:02}_chunk{i:02}']
  lines+=['']
 lines+=['end SClean.RowCoverageFacts',''];Path(f'SClean/RowCoverageFacts{g:02}.lean').write_text('\n'.join(lines))
print('coordinate chunks',len(parts))

# Aggregate the checked frame interfaces without re-running a monolithic reduction.
lines=[f'import SClean.RowCoverageFacts{g:02}' for g in range(3)]+['','namespace SClean.RowCoverageComplete','-- @ref LLP 0002.003#34-producers — total checked coverage of every source frame coordinate.','set_option maxRecDepth 1000000','set_option maxHeartbeats 1000000','set_option backward.isDefEq.respectTransparency true','attribute [local irreducible] Demand.proposal','','theorem checked (context : Nat) (bound : context < Demand.proposal.frames.size) : RowCoverage.frameShape context = true := by','  rw [RowCoverage.count] at bound','  have choices : '+' ∨ '.join(f'context = {i}' for i in range(22))+' := by omega','  rcases choices with '+' | '.join(f'h{i}' for i in range(22))]
for i in range(22):lines+=['  · subst context',f'    exact RowCoverageFacts.frame_{i:02}']
lines+=['','#print axioms checked','end SClean.RowCoverageComplete',''];Path('SClean/RowCoverageComplete.lean').write_text('\n'.join(lines))
