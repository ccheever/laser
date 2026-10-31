"""[inferred] Emit small numeric transition proofs from the inspected actual words."""
import re
from pathlib import Path
root=Path(__file__).parent
text=Path('raw/quote-numeric-inventory.log').read_text()
words={int(i):s for i,s in re.findall(r'^NUM (\d+): (.*)$',text,re.M)}
simp='''Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def'''
header='''namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false
'''
for chunk in range(6):
    lo,hi=1066+32*chunk,min(1066+32*(chunk+1),1250)
    out=['import SDscan.Split.Quote.Trim.Data\n',
         '/-! [inferred] Independently checked numeric transitions of the actual trimmer.\n-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain guarded arithmetic in the source loop.\n-/\n',header]
    for i in range(lo,hi):
        word=words[i];kind=word.split()[0].split('.')[-1]
        regs=[int(a,16) for a,b in re.findall(r'0x([0-9a-f]+)#(5)',word)]
        def write(d,v): return f'x := fun r => if r.val = {d} then {v} else s.x r'
        updates=['pc := s.pc+4'];proof='rfl'
        if kind=='logical':
            d,n,m=regs;assert n==31
            updates.append(write(d,f's.x {m}'))
        elif kind=='moveWide':
            d=regs[0];imm=int(re.search(r'0x([0-9a-f]+)#16',word)[1],16)
            updates.append(write(d,str(imm)))
        elif kind=='select':
            d,n,m=regs;assert n==m==31
            cond=int(re.search(r'0x([0-9a-f]+)#4',word)[1],16)
            updates.append(write(d,f'(if Arm64.condition s.flags {cond} then 0 else 1)'))
        elif kind=='addSub':
            subtract='true' in word.split()[2];flags=word.split()[3]=='true';d,n=regs[:2]
            rhs=f's.x {regs[2]}' if len(regs)==3 else str(int(re.search(r'imm 0x([0-9a-f]+)#64',word)[1],16))
            if d<31: updates.append(write(d,f'(s.x {n}{"-" if subtract else "+"}({rhs}))'))
            if flags: updates.append(f'flags := quoteFlags (s.x {n}) ({rhs})')
            args=word.split('Validator.Arm64.Instr.addSub',1)[1]
            helper='exec_sub' if subtract else 'exec_add'
            proof=f'''by
    change {{Arm64.execAdd s {args} with pc := s.pc+4}} = _
    rw [SShape.Split.Memory.Classifiers.{helper}]
    rfl'''
        elif kind=='memory':
            load=word.split()[1]=='true';d,n=regs[:2];size=1 if 'Size.b)' in word else 8
            if '.Address.reg ' in word: addr=f's.x {n}+s.x {regs[2]}'
            else:
                off=int(re.search(r'offset 0x([0-9a-f]+)#64',word)[1],16)
                addr=f's.x {n}+{off}'
            if load:updates.append(write(d,f'((s.mem.readLE ({addr}) {size}).setWidth 64)'))
            else:updates.append(f'mem := s.mem.writeLE ({addr}) {size} ((s.x {d}).setWidth {size*8})')
        else: updates=[]
        out.append(f'''theorem step_{i} (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit {i} s) : Facts start limit (nextIndex {i} s) (Arm64.exec (Dead.code {i}) s) := by
  have actual : Dead.code {i} = {word} := by decide +kernel
''')
        if updates:
            if kind in ['logical','memory','moveWide']:
                args=word.split('Validator.Arm64.Instr.'+kind,1)[1]
                fn={'logical':'execLogical','memory':'execMemory','moveWide':'execMoveWide'}[kind]
                proof=f'by\n    change {{Arm64.{fn} s {args} with pc := s.pc+4}} = _\n    dsimp only [Arm64.{fn},Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]\n    simp'
            if kind=='addSub':
                proof=proof.replace('    rfl','    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]\n    simp')
            out.append(f'  have executed : Arm64.exec ({word}) s = {{s with '+','.join(updates)+f'}} := {proof}\n')
        if kind=='branchCond':
            cond=int(re.search(r'branchCond 0x([0-9a-f]+)#4',word)[1],16)
            out.append(f'  cases chosen : Arm64.condition s.flags {cond}\n')
        elif kind=='compareBranch':
            nz='true' if ' true ' in word else 'false';reg=regs[0]
            out.append(f'  cases chosen : (s.read .x64 {reg} != 0) == {nz}\n')
        out.append('  all_goals unfold nextIndex\n  all_goals rw [actual]\n')
        if updates:out.append('  all_goals rw [executed]\n  all_goals clear actual executed\n')
        else:out.append('  all_goals clear actual\n')
        out.append(f'  all_goals simp_all +instances [{simp}'+(',Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits' if not updates else '')+','+','.join(f'show ({r} : Fin 31).val = {r} from rfl' for r in [0,3,4,9,11])+']\n')
        out.append('  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)\n\n')
    lo,hi=1066+32*chunk,min(1066+32*(chunk+1),1248)
    nums=range(lo,hi)
    tail=f"theorem chunk_{chunk} (i : Nat) (lo : {lo} ≤ i) (hi : i < {hi})\n    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)\n    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by\n  have options : "+' ∨ '.join('i = '+str(i) for i in nums)+' := by omega\n  rcases options with '+' | '.join('rfl' for i in nums)+'\n'+''.join(f'  · exact step_{i} start limit small state before\n' for i in nums)
    out.append(tail+'\nend SDscan.Split.Quote.Trim\n')
    (root/f'Step{chunk}.lean').write_text(''.join(out))
