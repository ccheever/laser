-- @ref LLP 0049.019.007#trail-caller
import Through
import ClientTests
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable Trail.Feed.Tests
set_option maxRecDepth 8192
set_option maxHeartbeats 5000000

def bank : Area := fun p => p%4 = 0 ∧ 4096 ≤ p ∧ p+4 ≤ 12304
def startRegs := Trail.args.set 30 32768

theorem room : Separated caller linkedEntries 16384 (16384+16) bank := by
  have start : 16384+16 ≤ caller.origin := by decide +kernel
  have others : ∀ a ∈ linkedEntries, 16384+16 ≤ a.origin := by
    intro a h
    simp only [linkedEntries,List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl <;> decide +kernel
  refine ⟨by decide,by decide,.inl start,fun a h => .inl (others a h),?_⟩
  intro p h
  unfold bank at h
  exact ⟨h.1,by omega,.inl (by omega),.inl (by omega),fun a h =>
    .inl (Nat.le_trans (by omega : p+4 ≤ 16384+16) (others a h))⟩

-- This is the same four writes and receipt as the two-leaf sample,
-- with the exact machine caller establishing the second invocation.
theorem billed :
    ∃ t, Run caller linkedEntries 16384 bank ⟨startRegs,env.read,16384+16,none⟩ t ∧
      t.mem = receipt env log 5 3 12296 27 ∧ Reusable views t.mem 12288 3 ∧
      (∀ p x, t.mem p = some x → bank p) ∧ t.mem 12288 = some 3 ∧
      t.mem 12292 = some 5 ∧ t.mem 12296 = some 27 ∧
      t.mem 8192 = some 8 ∧ t.mem 8196 = some 9 ∧ t.mem 8200 = some 7 := by
  have slot : Slot env := by constructor <;> first | decide +kernel | unfold offCode; decide +kernel
  have other : ConsumerSlot views env (env.output+8) := by
    constructor <;> first | decide +kernel | unfold offCode; decide +kernel
  have mem : accessible views env.read 0 := by
    refine ⟨⟨by decide,by decide,?_⟩,by decide,by decide,?_⟩
    · intro j hj
      change j < 6 at hj
      have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 := by omega
      rcases this with rfl|rfl|rfl|rfl|rfl|rfl <;> exact ⟨_,rfl⟩
    · intro j hj; omega
  have data : ∀ p x, env.read p = some x → bank p := by
    intro p x h
    change memory p = some x at h
    unfold memory at h
    split at h <;> first | contradiction | unfold bank; decide
  have buf : ∀ p, views.ptr ≤ p → p%4 = 0 → p+4 ≤ views.ptr+4*views.cap → bank p := by
    intro p l aligned high
    change 8192 ≤ p at l
    change p+4 ≤ 8192+4*3 at high
    exact ⟨aligned,by omega,by omega⟩
  obtain ⟨i,j,b,w,xs,a1,a2,t,_,_,_,arg,n,small,both,pre,_,_,_,exec,final,_,_,loan,area⟩ :=
    through (s:=startRegs) (by unfold Feed.args; decide +kernel) (by decide +kernel)
      (by unfold ReturnLink; decide +kernel) (by decide) (by decide) (by decide)
      slot withLoan other mem room data buf (by unfold bank; decide +kernel)
  have equal := both.2.2.2.2.2.1 160
  have same : initial a1.regs.r writer.source.params 0 = initial Trail.args.r writer.source.params 0 := by
    have params : writer.source.params = [.view 0,.edit 1,.scalar 2] := rfl
    rw [params]
    obtain ⟨_,_,src,len,ptr,cap⟩ := arg
    change word (a1.regs.r 1) = _ at len
    change word (a1.regs.r 3) = _ at cap
    change word (a1.regs.r 4) = _ at n
    simp only [initial,Nat.reduceAdd,src,len,ptr,cap,n] <;> rfl
  rw [same,Nat.add_comm,sample.2.2.2.2.2.1 b] at equal
  obtain ⟨rfl,packed⟩ := identifies equal
  change j ≤ 3 at small
  change pack 5 3 = pack i j at packed
  unfold pack at packed
  have hi : i = 5 := by omega
  have lo : j = 3 := by omega
  subst i j
  have v0 : xs 0 = 8 := Option.some.inj (pre 0 (by decide)).symm
  have v1 : xs 1 = 9 := Option.some.inj (pre 1 (by decide)).symm
  have v2 : xs 2 = 7 := Option.some.inj (pre 2 (by decide)).symm
  have price : Fare.total xs 3 = 27 := by simp [Fare.total,v0,v1,v2,word]
  rw [price] at final
  refine ⟨t,⟨_,exec⟩,final,loan,area,?_⟩
  rw [final]
  decide +kernel

-- Mutate just the source half of the handoff. Using the number of
-- consumed edges (5) as live length (3) would fail the second call.
def high := caller.ops.set 5 (.load 2 5 4)
theorem wrongHalf : ¬ Supplies cell high := by
  intro supply
  obtain ⟨a,entered,_,_,_,_,_,post⟩ :=
    supply startRegs 16384 caller.origin env.read (by decide) (by decide) (by decide) (by decide)
  obtain ⟨b,resume,_,_,count,_⟩ := (post startRegs).2 fareEnv.read 3
    (by rw [(post startRegs).1]; rfl)
  have wrong : ((Link.enter 16384 caller.origin high ⟨startRegs,env.read,16384+16,none⟩).bind
      (fun c => Link.resume 16384 high
        (c.back (writer.frame.bank c.regs startRegs) fareEnv.read))).map
          (fun cpu => W (cpu.regs.r 2)) = some 5 := rfl
  rw [entered] at wrong
  change (Link.resume 16384 high
    (a.back (writer.frame.bank a.regs startRegs) fareEnv.read)).map (fun cpu => W (cpu.regs.r 2)) = some 5 at wrong
  rw [resume] at wrong
  exact (by decide : 5 ≠ W 3) ((Option.some.inj wrong).symm.trans count)

-- Caller inputs agree with one another only when the writer proof
-- is used. A register contract cannot substitute for a memory one.
def other := if selected.read startRegs 3 = 3 then register 6 else cell
theorem otherChannel : ¬ Supplies other caller.ops := by
  intro supply
  obtain ⟨a,entered,_,_,_,_,_,post⟩ :=
    supply startRegs 16384 caller.origin env.read (by decide) (by decide) (by decide) (by decide)
  obtain ⟨b,resume,_,_,count,_⟩ := (post startRegs).2 fareEnv.read 3
    (by rw [(post startRegs).1]; rfl)
  have actual : ((Link.enter 16384 caller.origin caller.ops ⟨startRegs,env.read,16384+16,none⟩).bind
      (fun c => Link.resume 16384 caller.ops
        (c.back (writer.frame.bank c.regs startRegs) fareEnv.read))).map
          (fun cpu => W (cpu.regs.r 2)) = some (selected.read startRegs 3) := rfl
  rw [entered] at actual
  change (Link.resume 16384 caller.ops
    (a.back (writer.frame.bank a.regs startRegs) fareEnv.read)).map (fun cpu => W (cpu.regs.r 2)) = _ at actual
  rw [resume] at actual
  have different : selected.read startRegs 3 ≠ other.read startRegs 3 :=
    by decide +kernel
  exact different ((Option.some.inj actual).symm.trans count)

#print axioms otherChannel
#print axioms wrongHalf
#print axioms billed
end Trail.Feed.Charge
