-- @ref LLP 0049.017.011#provider-substitution
import Joint
namespace Fir.Hot
open ArmBlock ArmBlock.Link Laser.Portable Trail Trail.Feed Trail.Feed.Charge Trail.Feed.Tests
set_option maxRecDepth 8192
set_option maxHeartbeats 5000000

-- Pop 7. Append and immediately pop 42. Optionally do it again
-- with 43. Pop 9. The last append remains visible in a vacated cell.
def len (again : Bool) := if again then 6 else 4
def lastID (again : Bool) := if again then 43 else 42
def input (again : Bool) : Writes :=
  [(4096,7),(4100,42),(4104,42),(4108,if again then 43 else 9),(4112,43),(4116,9)]
def writes (again : Bool) : Writes :=
  if again then [(8200,42),(8200,43)] else [(8200,42)]
def request (again : Bool) : Views := ⟨4096,len again,8192,3⟩
def regs (again : Bool) := secondRegs.set 1 (len again)
def next (again : Bool) (m : Memory) : Env :=
  ⟨writer.origin,applyWrites m (input again),12288⟩
def returned := receipt env log 5 3 12296 27

def result (again : Bool) (m : Memory) : Prop :=
  let e := next again m
  let s : Cpu := ⟨regs again,e.read,16384+16,none⟩
  ∃ a u b, Link.enter 16384 caller.origin caller.ops s = some a ∧
    agrees delivery e a.regs b (writes again) (pack (len again) 1) ∧
    Run caller linkedEntries 16384 bank s u ∧
    u.mem 12288 = some 1 ∧ u.mem 12292 = some (len again) ∧ u.mem 12296 = some 9 ∧
    u.mem 8192 = some 8 ∧ u.mem 8196 = some 9 ∧ u.mem 8200 = some (lastID again)

theorem hot (again : Bool) :
    ∃ t, Elm.ArmBlock.Link.Run Elm.Laser.Portable.caller Elm.Laser.Portable.linkedEntries
      16384 bank ⟨Elm.Trail.Feed.Charge.startRegs,Elm.Trail.env.read,16384+16,none⟩ t ∧
      t.mem 12288 = some (W ((regs again).r 4)) ∧ t.mem 12296 = some 27 ∧
      result again t.mem := by
  obtain ⟨t,first,prior,ready,area,live,_,bill,_⟩ := Elm.Trail.Feed.Charge.billed
  refine ⟨t,first,by cases again <;> exact live,bill,?_⟩
  have loan : Reusable views t.mem 12288 3 := Switch.transfer ready
  change t.mem = returned at prior
  rw [prior] at loan area ⊢
  let e := next again returned
  let a := request again
  have mem : accessible a e.read 3 := by
    refine loan.2.2 a e.read 3 rfl rfl (by decide) ?_ ⟨?_,Nat.le_refl _,?_⟩
    · intro j hj
      change j < 3 at hj
      have : j = 0 ∨ j = 1 ∨ j = 2 := by omega
      rcases this with rfl|rfl|rfl <;> cases again <;> rfl
    · cases again <;> decide
    · intro j hj
      have h : j < 6 := Nat.lt_of_lt_of_le hj (by cases again <;> decide)
      have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 := by omega
      rcases this with rfl|rfl|rfl|rfl|rfl|rfl <;> cases again <;> exact ⟨_,rfl⟩
  have slot : Slot e := by
    cases again <;> constructor <;> first | rfl | decide +kernel | unfold offCode; decide +kernel
  have authorized : Loans a e := by
    constructor
    · cases again <;> exact ⟨by decide,by decide,by decide,by decide⟩
    · cases again <;> decide
    · exact withLoan.data
    · exact withLoan.text
  have other : ConsumerSlot a e (e.output+8) := by
    constructor <;> cases again <;> first | decide +kernel | unfold offCode; decide +kernel
  have data : ∀ p x, e.read p = some x → bank p := by
    apply covers (w:=input again) area
    intro p x hit
    simp only [input,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at hit
    rcases hit with ⟨rfl,_⟩|⟨rfl,_⟩|⟨rfl,_⟩|⟨rfl,_⟩|⟨rfl,_⟩|⟨rfl,_⟩ <;> unfold Elm.Trail.Feed.Charge.bank <;> decide
  have buf : ∀ p, a.ptr ≤ p → p%4 = 0 → p+4 ≤ a.ptr+4*a.cap → bank p := by
    intro p l aligned h
    change 8192 ≤ p at l
    change p+4 ≤ 8192+4*3 at h
    exact ⟨aligned,by omega,by omega⟩
  have arg : Feed.args a e (regs again) := by cases again <;> exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  obtain ⟨i,j,b,w,xs,firstCall,_,u,_,_,entered,h,n,le,both,pre,_,_,_,exec,last,_⟩ :=
    through arg (n:=3) (by cases again <;> rfl)
      (by cases again <;> unfold ReturnLink <;> decide +kernel) (by decide)
      (by cases again <;> decide) (show 12288+16 ≤ _ by decide) slot authorized other mem room data buf
      (by cases again <;> unfold bank <;> decide)
  have same : initial firstCall.regs.r writer.source.params 0 =
      initial (regs again).r writer.source.params 0 := by
    have params : writer.source.params = [.view 0,.edit 1,.scalar 2] := rfl
    rw [params]
    obtain ⟨_,_,src,len,ptr,cap⟩ := h
    change word (firstCall.regs.r 1) = _ at len
    change word (firstCall.regs.r 3) = _ at cap
    change word (firstCall.regs.r 4) = _ at n
    simp only [initial,Nat.reduceAdd,src,len,ptr,cap,n] <;> cases again <;> rfl
  have source : run e.read 160 (initial (regs again).r writer.source.params 0) writer.source.body =
      prependWrites (writes again) (.value (pack (len again) 1)) := by cases again <;> decide +kernel
  have equal := both.2.2.2.2.2.1 160
  rw [same,Nat.add_comm,Laser.Portable.stable (by rw [source]; cases again <;> rfl) b,source] at equal
  obtain ⟨rfl,packed⟩ := identifies equal
  change j ≤ 3 at le
  unfold pack at packed
  have hi : i = len again := by omega
  have lo : j = 1 := by omega
  subst i j
  have v0 : xs 0 = 8 := by
    have read := (pre 0 (by decide)).symm
    cases again <;> exact Option.some.inj read
  have price : Fare.total xs 1 = 9 := by simp [Fare.total,v0,word]
  refine ⟨firstCall,u,b,entered,both,⟨_,exec⟩,?_⟩
  rw [last,price]
  cases again <;> decide +kernel

-- Use the same input that took the cached comparison in the
-- switched proof. Copying the count reaches capacity after two inputs.
theorem wrongHot :
    run (next false returned).read 160 (initial (regs false).r writer.source.params 0)
      writer.source.body = prependWrites (writes false) (.value (pack 4 1)) ∧
    pack 4 1 ≠ pack 2 3 ∧
    ∃ pc t, Edit.Runs countWords (next false returned) 0 (regs false) (writes false) pc t ∧
      Wide.End countWords (Edit.replay (next false returned) (writes false)) pc t (pack 2 3) := by
  refine ⟨by decide +kernel,by decide +kernel,?_⟩
  have check : Wide.checkWith (fun _ => true) countWords (pack 2 3) (writes false)
      (next false returned) 0 (regs false) [] = true := by decide +kernel
  simpa using Wide.executedWith check

#print axioms wrongHot
#print axioms hot
end Fir.Hot
