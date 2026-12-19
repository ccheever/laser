-- @ref LLP 0049.019.007#trail-caller
import Transport
import Again
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- An ordered edit can introduce only cells in the caller's area.
theorem covers {area : Area} {m : Memory} {w : Writes}
    (initial : ∀ p x, m p = some x → area p)
    (edits : ∀ p x, (p,x) ∈ w → area p) :
    ∀ p x, applyWrites m w p = some x → area p := by
  induction w generalizing m with
  | nil => exact initial
  | cons entry ws ih =>
    obtain ⟨p,x⟩ := entry
    apply ih (m:=update m p x)
    · intro q v atCell
      by_cases equal : q = p
      · subst q
        exact edits p x (by simp)
      · exact initial q v (by simpa [update,equal] using atCell)
    · exact fun q v hit => edits q v (by simp [hit])

-- Separate the reader's obligation from the choice of transport.
-- It must work for every admissible state, including scratch values.
def Reads (a : Views) (e : Env) (w : Writes) (i j price : Nat) :=
  let m := publishedEnv e w i j (e.output+8)
  ∀ r, uses a m.read e.output (e.output+8) r →
    run m.read (3*j+5) (initial r.r reader.source.params 0) reader.source.body = .value price ∧
    ∃ k u, Edit.Runs reader.words m 0 r [] k u ∧ fetch reader.words k = some .ret ∧
      u.r 0 = 0 ∧ u.result = some price ∧ reader.frame.kept r u

-- @ref LLP 0049.017.011#checking-the-consumer-once
-- The open proof requires these exact facts of every binding.
section BoundImage
theorem callSites : caller.checked linkedEntries = true ∧
    connects caller.ops writer reader ∧ writer ∈ linkedEntries ∧ reader ∈ linkedEntries ∧
    permitted writer = true ∧ permitted reader = true ∧
    writer.frame.scalar 30 = false ∧ reader.frame.scalar 29 = false ∧
    reader.frame.scalar 30 = false :=
  ⟨callerWords,by unfold connects; decide +kernel,.head _,.tail _ (.head _),
    by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel⟩
end BoundImage

-- Neither the caller nor its return convention depends on the
-- algorithm's choice between a valid result and an error receipt.
theorem bridge (via : Handoff) {a : Views} {e : Env} {s : State} {base n : Nat} {area : Area}
    (entry : args a e s) (count : W (s.r 4) = n)
    (frame : ReturnLink s) (aligned : base%16 = 0)
    (ptr : a.ptr < 18446744073709551616)
    (out : e.output+16 ≤ 18446744073709551616)
    (slot : Slot e)
    (room : Separated caller linkedEntries base (base+16) area)
    (data : ∀ p x, e.read p = some x → area p)
    (outArea : area e.output ∧ area (e.output+4) ∧ area (e.output+8))
    (postcondition : Nat → Nat → Nat → Writes → Nat → Prop)
    (plan : ∀ r, args a e r → W (r.r 4) = n →
      ∃ i j b w price, i < 4294967296 ∧ j < 4294967296 ∧
        agrees via.exits e r b w (pack i j) ∧ (∀ p x, (p,x) ∈ w → area p) ∧
        postcondition i j b w price ∧ Reads a e w i j price) :
    ∃ (i j b : Nat) (w : Writes) (price : Nat) (a1 a2 t : Cpu),
      postcondition i j b w price ∧
      Link.enter base caller.origin caller.ops ⟨s,e.read,base+16,none⟩ = some a1 ∧
      args a e a1.regs ∧ W (a1.regs.r 4) = n ∧
      agrees via.exits e a1.regs b w (pack i j) ∧
      uses a (publishedEnv e w i j (e.output+8)).read e.output (e.output+8) a2.regs ∧
      run (publishedEnv e w i j (e.output+8)).read (3*j+5)
        (initial a2.regs.r reader.source.params 0) reader.source.body =
        .value price ∧
      (∃ u, Leaf area writer a1 u w ∧ via.carrier.test (pack i j) u.regs = true ∧
        u.mem = (publishedEnv e w i j (e.output+8)).read ∧
        u.regs.r 30 = returnPc caller.origin caller.ops ∧ u.regs.r 0 = 0 ∧
        Link.resume base caller.ops u = some a2 ∧ a2.mem = u.mem ∧
        W (a2.regs.r 2) = j ∧ Leaf area reader a2 t []) ∧
      Recorded caller linkedEntries base area ⟨s,e.read,base+16,none⟩ t [w,[]] ∧
      t.mem = receipt e w i j (e.output+8) price ∧
      (∀ p x, t.mem p = some x → area p) := by
  obtain ⟨a1,pre,align,unchanged,link,pass,low,resumeArgs⟩ :=
    via.arrival s base caller.origin e.read aligned (by rw [entry.2.2.2.2.1]; exact ptr)
      (by rw [entry.2.1]; exact slot.align) (by rw [entry.2.1]; exact out)
  have ok := pass a e entry
  obtain ⟨i,j,b,w,price,hi,lo,both,edits,done,read⟩ :=
    plan a1.regs ok (by rw [low]; exact count)
  let m := publishedEnv e w i j (e.output+8)
  have writerAgreement := both
  obtain ⟨_,_,_,valid,_,_,_,pc,t,run1,empty,d,r,o,k,u,f,addr,val,last,ret,status,res,kept,packet⟩ := both
  have access : Access area e a1 :=
    ⟨ok.1, fun p x h => ⟨data p x h, by rw [unchanged]; exact h⟩⟩
  have call : Leaf area writer a1 (a1.back u m.read) w := by
    have proof := Leaf.wide (a:=writer) slot.origin access edits outArea.1 outArea.2.1
      valid run1 empty f addr val last ret res
    rw [unchanged] at proof
    exact proof
  have cell : m.read e.output = some j := (published (Edit.replay e w) i j hi lo).1
  have small : W j = j := Nat.mod_eq_of_lt lo
  have returnedBank := resumeArgs u
  rw [kept.bank_eq] at returnedBank
  obtain ⟨baseKept,arrive⟩ := returnedBank
  obtain ⟨a2,post,p,c,num,q,clear,fp,lr,sp,free,readMem⟩ :=
    arrive m.read j (by rw [baseKept,entry.2.1,small]; exact cell)
  have suppliedCount : W (a2.regs.r 2) = j :=
    num.trans (via.arrived packet (unpack i j hi lo).1)
  have usesReader : uses a m.read e.output (e.output+8) a2.regs :=
    ⟨clear,p.trans entry.2.2.2.2.1,c.trans entry.2.2.2.2.2,
      by rw [suppliedCount]; exact cell,by rw [q,entry.2.1]⟩
  obtain ⟨portable,k2,u2,run2,ret2,status2,result2,kept2⟩ := read a2.regs usesReader
  have permittedAfter : ∀ p x, m.read p = some x → area p := by
    apply covers (covers data edits) (w:=Edit.pairW e.output (pack i j) (pack i j / 4294967296))
    intro p x hit
    simp only [Edit.pairW,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at hit
    rcases hit with ⟨rfl,_⟩|⟨rfl,_⟩
    · exact outArea.1
    · exact outArea.2.1
  have access2 : Access area m a2 :=
    ⟨clear,fun p x h => ⟨permittedAfter p x h, by rw [readMem]; exact h⟩⟩
  have tail : Leaf area reader a2 (a2.back u2 (receipt e w i j (e.output+8) price)) [] := by
    have proof := Leaf.narrow (a:=reader) rfl access2 outArea.2.2 (run2.readOnly rfl) ret2 result2
    rw [readMem] at proof
    exact proof
  have finalArea : ∀ p x, receipt e w i j (e.output+8) price p = some x → area p := by
    intro p x hit
    by_cases target : p = e.output+8
    · exact target.symm ▸ outArea.2.2
    · exact permittedAfter p x (by simpa [receipt,update,target] using hit)
  obtain ⟨checked,shape,hasWriter,hasReader,clobbers1,clobbers2,lr1,fp2,lr2⟩ := callSites
  have returned := (kept.1 30 lr1).trans link
  rw [via.checked] at packet
  refine ⟨i,j,b,w,price,a1,a2,a2.back u2 (receipt e w i j (e.output+8) price),
    done,pre,ok,by rw [low]; exact count,writerAgreement,usesReader,portable,
    ⟨a1.back u m.read,call,packet,rfl,returned,status,post,readMem,suppliedCount,tail⟩,
    ?_,rfl,finalArea⟩
  exact Link.pair (a:=writer) (b:=reader) checked room data rfl frame
    shape hasWriter hasReader pre align call
    returned status
    (Link.stable (a:=writer) clobbers1 kept) post
    (by rw [sp,Nat.add_mod,aligned]) tail sp free
    ((kept2.1 29 fp2).trans fp)
    ((kept2.1 30 lr2).trans lr) status2
    (Link.stable (a:=reader) clobbers2 kept2)

#print axioms bridge
end Trail.Feed.Charge
