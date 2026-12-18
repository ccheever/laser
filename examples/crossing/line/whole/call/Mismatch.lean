-- @ref LLP 0049.019.007#carry-words-in-preserved-registers
import Probe
import Space
namespace Line.Edit.Joint.Mismatch
open ArmBlock ArmBlock.Link Laser.Portable

-- A clobber permits losing the query. Check separately that the
-- actual old producer does lose it on this exact input.
def src := sourceCpu .exact Probe.init 16384 0 16

def wrong (a : Cpu) (u : State) : Bool :=
  match Link.resume 16384 caller.ops (a.back u (marked 0 (view .exact 0).env.read)) with
  | none => false
  | some b =>
    u.r 30 == returnPc caller.origin caller.ops && u.r 16 == 1176 &&
    W (b.regs.r 3) == 1176 && b.regs.r 30 == src.regs.r 30 &&
    Trace.seek mainEntry.words Wide.exit (Wide.returned mainEntry.words 48) 256 true
      (restrict (view .exact 0)) 0 b.regs []

def mismatch :=
  match enter 16384 caller.origin caller.ops src with
  | none => false
  | some a => Wide.checkWith (wrong a) writer.words (value .exact) (logFor .exact)
      (start (input .exact) 10000) 0 a.regs []

theorem lost :
    connects caller.ops writer mainEntry ∧ caller.checked linkedEntries = true ∧
    W (src.regs.r 7) = 0 ∧ (view .exact 0).spec = 0 ∧ mismatch = true := by
  unfold connects
  decide +kernel

-- Extract execution witnesses for both legs of the counterexample.
-- Keep this distinct from a rejected adapter with no bad leaf run.
def badRank (a : Cpu) (u : State) :=
  u.r 30 = returnPc caller.origin caller.ops ∧ u.r 16 = 1176 ∧
  ∃ b, Link.resume 16384 caller.ops (a.back u (marked 0 (view .exact 0).env.read)) = some b ∧
    W (b.regs.r 3) = 1176 ∧ b.regs.r 30 = src.regs.r 30 ∧
    ∃ k t, ArmBlock.Edit.Runs mainEntry.words (restrict (view .exact 0)) 0 b.regs [] k t ∧
      fetch mainEntry.words k = some .ret ∧ t.r 0 = 0 ∧ t.result = some 48

theorem witnessed :
    let e := start (input .exact) 10000
    ∃ a pc s, enter 16384 caller.origin caller.ops src = some a ∧
      ArmBlock.Edit.Runs writer.words e 0 a.regs (logFor .exact) pc s ∧
      Wide.End writer.words (ArmBlock.Edit.replay e (logFor .exact)) pc s
        (value .exact) (badRank a) := by
  have h := lost.2.2.2.2
  unfold mismatch at h
  split at h
  · contradiction
  · rename_i a first
    obtain ⟨pc,s,run,empty,d,r,o,k,u,f,p,v,last,ret,status,res,fail⟩ := Wide.executedWith h
    refine ⟨a,pc,s,first,run,empty,d,r,o,k,u,f,p,v,last,ret,status,res,?_⟩
    unfold wrong at fail
    split at fail
    · exact False.elim (Bool.false_ne_true fail)
    · rename_i b steps
      simp only [Bool.and_eq_true,beq_iff_eq] at fail
      obtain ⟨⟨⟨⟨link,x⟩,q⟩,lr⟩,trace⟩ := fail
      obtain ⟨j,t,w,path,done⟩ := Trace.sound trace
      simp only [Wide.returned,decide_eq_true_eq,List.nil_append] at done
      obtain ⟨rfl,stop,ok,out⟩ := done
      exact ⟨link,x,b,steps,q,lr,j,t,path.run,stop,ok,out⟩

private theorem layout {a} (pre : enter 16384 caller.origin caller.ops src = some a) :
    a.sp%16=0 ∧ a.mem = original .exact 0 ∧ a.regs.result=none ∧
    ∀ (u : State) (m : Memory) (b : Cpu), Link.resume 16384 caller.ops (a.back u m)=some b →
      b.mem=m ∧ b.sp=16400 ∧ b.saved=none ∧ b.regs.r 29=src.regs.r 29 ∧
      b.regs.r 30=src.regs.r 30 ∧ b.regs.result=none := by
  simp [enter,lead,List.takeWhile,caller,localOp,src,sourceCpu,Link.segment,localStep,guard,
    Cpu.set,State.set] at pre
  subst a
  simp [Link.resume,lead,after,List.takeWhile,List.dropWhile,localOp,caller,Cpu.back,Cpu.set,
    State.set,Link.segment,localStep,guard,src,sourceCpu,Probe.init]
  rfl

private theorem readOnly {ws e pc s w k t} (r : ArmBlock.Edit.Runs ws e pc s w k t)
    (empty : w = []) : Runs ws e pc s k t := by
  induction r with
  | same => exact .same
  | plain f h _ ih => exact .step f h (ih empty)
  | store | storeW | storePost => contradiction

set_option maxRecDepth 8192 in
theorem wrongResult : ∃ t, Run caller linkedEntries 16384 (area .exact) src t ∧
    t.mem 10008 = some 48 ∧ (view .exact 0).spec = 0 := by
  obtain ⟨a,pc,t,pre,run,empty,d,b,o,k,u,f,addr,val,last,ret,status,res,link,_,j,post,
    _,_,n,v,hit,stop,ok,out⟩ := witnessed
  obtain ⟨align,mem,none,step⟩ := layout pre
  obtain ⟨read,top,released,fp,lr,free⟩ := step _ _ _ post
  have access : Access (area .exact) (start (input .exact) 10000) a := by
    refine ⟨none,fun p x dataAt => ⟨initialArea dataAt,?_⟩⟩
    change (data .exact).memory p = some x at dataAt
    simp [mem,original,marked,dataAt]
  have call := Leaf.wide (a:=writer) rfl access (edits .exact)
    (by change area .exact 10000; exact ⟨by decide,.inr (.inr (by decide))⟩)
    (by change area .exact 10004; exact ⟨by decide,.inr (.inr (by decide))⟩)
    run empty f addr val last ret res
  rw [mem] at call
  change Leaf _ _ _ (a.back u (applyWrites (applyWrites (marked 0 (data .exact).memory)
    (logFor .exact)) (ArmBlock.Edit.pairW 10000 (value .exact) (value .exact / 4294967296)))) at call
  rw [commute,commute] at call
  have check : writer.frame.check writer.words = true := by decide +kernel
  have pub : writer.frame.kept t {t with result:=some (value .exact)} :=
    ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  have kept := ((ArmBlock.Edit.preserved check run).chain pub).chain (ArmBlock.Edit.preserved check last)
  have access2 : Access (area .exact) (restrict (view .exact 0)) j := by
    refine ⟨free,fun p x dataAt => ?_⟩
    obtain ⟨valid,hp⟩ := searchArea dataAt
    exact ⟨valid,by simp [read,marked,hp]⟩
  have tail := Leaf.narrow (a:=mainEntry) rfl access2
    (by change area .exact 10008; exact ⟨by decide,.inr (.inr (by decide))⟩)
    (readOnly hit rfl) stop out
  have preserved := ArmBlock.Edit.preserved (f:=mainEntry.frame) (by decide +kernel) hit
  refine ⟨_,Link.pair (s:=src) lost.2.1 (space .exact) (fullArea .exact 0) rfl
    (by unfold ReturnLink; decide +kernel) lost.1 (List.Mem.tail _ (.head _)) (.head _)
    pre align call link status (Link.stable (a:=writer) (by decide +kernel) kept)
    post (by rw [top]) tail top released
    ((preserved.1 29 (by decide +kernel)).trans fp)
    ((preserved.1 30 (by decide +kernel)).trans lr) ok ?_,rfl,lost.2.2.2.1⟩
  have final := Link.stable (a:=mainEntry) (by decide +kernel) preserved
  exact ⟨final.1,final.2.1,fun bad => by contradiction⟩

#print axioms wrongResult

theorem refused : ¬ Supplies .packed caller.ops 16 ∧
    Probe.diagnose .packed caller.ops 16 = some .positionW3 :=
  ⟨Probe.refused (by decide +kernel),by decide +kernel⟩

#print axioms witnessed
#print axioms lost
#print axioms refused
end Line.Edit.Joint.Mismatch
