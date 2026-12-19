-- @ref LLP 0049.019.007#trail-caller
import Client
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable Trail.Feed.Tests
set_option maxRecDepth 8192
set_option maxHeartbeats 5000000

def another (m : Memory) : Env :=
  ⟨writer.origin,update (update m 4096 7) 4100 9,12288⟩
def small : Views := ⟨4096,2,8192,3⟩
def secondRegs := resumeArgs.set 30 32768

-- Overwrite just two input cells. No assumptions on the second set
-- of live words. They come from the first machine return.
theorem twice :
    ∃ t u, Run caller linkedEntries 16384 bank ⟨startRegs,env.read,16384+16,none⟩ t ∧
      t.mem 12288 = some (W (secondRegs.r 4)) ∧ t.mem 12296 = some 27 ∧
      Run caller linkedEntries 16384 bank ⟨secondRegs,(another t.mem).read,16384+16,none⟩ u ∧
      u.mem 12288 = some 1 ∧ u.mem 12292 = some 2 ∧ u.mem 12296 = some 9 ∧
      u.mem 8192 = some 8 ∧ u.mem 8196 = some 9 ∧ u.mem 8200 = some 7 := by
  obtain ⟨t,first,prior,ready,area,live,_,bill,_⟩ := billed
  let e := another t.mem
  have mem : accessible small e.read 3 := by
    refine ready.2.2 small e.read 3 rfl rfl (by decide) ?_ ⟨by decide,by decide,?_⟩
    · intro j _
      change update (update t.mem 4096 7) 4100 9 (8192+4*j) = _
      simp [update,views,show 8192+4*j ≠ 4096 by omega,show 8192+4*j ≠ 4100 by omega]
    · intro j hj
      change j < 2 at hj
      have : j = 0 ∨ j = 1 := by omega
      rcases this with rfl|rfl <;> exact ⟨_,rfl⟩
  have slot : Slot e := by
    change Slot (another t.mem)
    constructor <;> first | rfl | (simp only [another,offCode] <;> decide +kernel)
  have loan : Loans small e := by
    constructor
    · exact ⟨by decide,by decide,by decide,by decide⟩
    · change 0 < 2 → 4096+4*2 ≤ 12288 ∨ 12288+8 ≤ 4096; decide
    · exact withLoan.data
    · exact withLoan.text
  have other : ConsumerSlot small e (e.output+8) := by
    change ConsumerSlot small (another t.mem) (12288+8)
    constructor <;> first | decide +kernel | simp only [another,offCode]; decide +kernel
  have input : ∀ p x, e.read p = some x → bank p := by
    apply covers (w:=[(4096,7),(4100,9)]) area
    intro p x hit
    simp only [List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at hit
    rcases hit with ⟨rfl,_⟩|⟨rfl,_⟩ <;> unfold bank <;> decide
  have buf : ∀ p, small.ptr ≤ p → p%4 = 0 → p+4 ≤ small.ptr+4*small.cap → bank p := by
    intro p l aligned h
    change 8192 ≤ p at l
    change p+4 ≤ 8192+4*3 at h
    exact ⟨aligned,by omega,by omega⟩
  have out : bank e.output ∧ bank (e.output+4) ∧ bank (e.output+8) := by
    change bank 12288 ∧ bank (12288+4) ∧ bank (12288+8)
    unfold bank; decide
  have arg : args small e secondRegs := ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  obtain ⟨i,j,b,w,xs,a1,a2,u,_,_,_,h,n,le,both,pre,_,_,_,exec,last,_⟩ :=
    through arg (by decide +kernel) (by unfold ReturnLink; decide +kernel) (by decide)
      (by decide) (show 12288+16 ≤ _ by decide) slot loan other mem room input buf out
  have equal := both.2.2.2.2.2.1 80
  have same : initial a1.regs.r writer.source.params 0 = initial resumeArgs.r writer.source.params 0 := by
    have params : writer.source.params = [.view 0,.edit 1,.scalar 2] := rfl
    rw [params]
    obtain ⟨_,_,src,len,ptr,cap⟩ := h
    change word (a1.regs.r 1) = _ at len
    change word (a1.regs.r 3) = _ at cap
    change word (a1.regs.r 4) = _ at n
    simp only [initial,Nat.reduceAdd,src,len,ptr,cap,n] <;> rfl
  let next := another (receipt env log 5 3 12296 27)
  have source : run next.read 80 (initial resumeArgs.r writer.source.params 0)
      writer.source.body = .value (pack 2 1) := by unfold next; decide +kernel
  have backing : e = next := congrArg another prior
  rw [backing,same,Nat.add_comm,Laser.Portable.stable (by rw [source]; rfl) b,source] at equal
  obtain ⟨rfl,packed⟩ := identifies (a:=[]) equal
  change j ≤ 3 at le
  change pack 2 1 = pack i j at packed
  unfold pack at packed
  have hi : i = 2 := by omega
  have lo : j = 1 := by omega
  subst i j
  rw [backing] at pre last
  have v0 : xs 0 = 8 := Option.some.inj (pre 0 (by decide)).symm
  have price : Fare.total xs 1 = 9 := by simp [Fare.total,v0,word]
  refine ⟨t,u,first,live,bill,exec,?_⟩
  rw [last,price]
  unfold next; decide +kernel

#print axioms twice
end Trail.Feed.Charge
