-- @ref LLP 0049.017.011#checking-the-k-caller
import Connect
namespace Settle
open Laser.Portable Laser.Portable.Compose Laser.Portable.Composed ArmBlock Sequence Trail
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

-- The portable wrapper never materializes the ABI packet between
-- calls. Reuse the provider's theorem on both memories separately.
def edited (m : Memory) (b : Batch) := applyWrites (loadInput m b.input) b.edits

theorem readable (p : Provider) {m cap n b u}
    (exec : linked p m cap n b u) (capacity : cap ≤ 1024) :
    ∃ xs, Fare.prefixAt (edited m b) 8192 b.live xs ∧
      Fare.prefixAt (published m b) 8192 b.live xs := by
  have same := exec.2.2.1
  obtain ⟨_,_,_,le,ready⟩ := exec.2.2.2.2.2
  rw [same] at ready
  let xs := fun i => ((Sequence.finish m b) (8192+4*i)).getD 0
  have before : Fare.prefixAt (published m b) 8192 b.live xs := by
    intro i hi
    obtain ⟨x,h⟩ := ready i hi
    have far : 8192+4*i ≠ 12296 := by omega
    simp [xs,h]
    simpa [Sequence.finish,update,far] using h
  refine ⟨xs,?_,before⟩
  intro i hi
  exact (Wide.untouched ⟨0,edited m b,12288⟩ (pack b.consumed b.live) (8192+4*i)
    (.inl (show 8192+4*i < 12288 by omega))).symm.trans (before i hi)

def priced (mem : Memory) (cap j : Nat) :=
  run mem (3*j+5) (initial (fee cap j) Quoted.fare.params 0) Quoted.fare.body

theorem feeAt (p : Provider) {mem cap j xs} (capacity : cap ≤ 1024) (le : j ≤ cap)
    (reads : Fare.prefixAt mem 8192 j xs) :
    priced mem cap j = .value (Fare.answer xs cap j) := by
  letI := p.binding
  letI := p.readerOK
  let e : Env := ⟨reader.origin,mem,12296⟩
  let s : State := {start 0 0 0 with r := fee cap j}
  have data : Fare.storage e 8192 cap j xs :=
    fun _ _ => ⟨fun _ => ⟨by decide,by omega⟩,reads⟩
  have source := (Fare.agrees (e:=e) (s:=s) (xs:=xs)
    ⟨rfl,rfl,show 12296+4 ≤ _ by decide⟩ rfl
    ⟨show 12296%4 = 0 by decide,show 12296+4 ≤ _ by decide,by simp⟩ rfl
    (Nat.mod_eq_of_lt (show cap < 4294967296 by omega))
    (Nat.mod_eq_of_lt (show j < 4294967296 by omega)) data).2.2.1
  have same : reader.source = Quoted.fare := p.fare
  rw [same] at source
  exact source

theorem leafCall (d : Definition) (m : Memory) (k : Nat) (rest : List Nat)
    (events : List Event) (args : List Nat) (length : args.length = output d.params)
    (w : Writes) (x : Nat)
    (range : fits (if d.wideResult then 8 else 4) x = true)
    (h : run m k (initial (fun i => args[i]?.getD 0) d.params 0) d.body =
      prependWrites w (.value x)) :
    (leaf d).invoke ⟨m,k::rest,events⟩ args =
    some (⟨applyWrites m w,rest,events ++ [⟨d.name,args,w,x⟩]⟩,[x]) := by
  simp [Compose.Function.invoke,leaf,guard,length,h,collectEdits,Layout.accepts,range]

theorem raw (cached : Bool) (p : Provider) {m cap n b u} (capacity : cap ≤ 1024)
    (prior : owns m cap n) (exec : linked p m cap n b u) (ok : source m cap n b = true) :
    (route cached).invoke (initialWorld m b) (arguments b.input.length cap n) =
      some (finalWorld cached m cap n b,[pack b.consumed b.live,b.price]) := by
  unfold source at ok
  dsimp only at ok
  obtain ⟨len,live,out,paid⟩ := of_decide_eq_true ok
  obtain ⟨xs,pre,post⟩ := readable p exec capacity
  have original := feeAt p capacity live pre
  have other := feeAt p capacity live post
  have result : priced (edited m b) cap b.live = .value b.price :=
    original.trans (other.symm.trans paid)
  have limit := prior.2.2.2.1
  have length : word b.input.length = b.input.length := Nat.mod_eq_of_lt (by omega)
  have size : word cap = cap := Nat.mod_eq_of_lt (by omega)
  have used : word n = n := Nat.mod_eq_of_lt (by omega)
  have low : word (pack b.consumed b.live) = b.live := by unfold word pack; omega
  have wide : pack b.consumed b.live < 18446744073709551616 := by
    obtain ⟨_,_,_,agreed⟩ := exec.2.1
    obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,eq,_⟩ := agreed
    rw [← eq]
    exact Nat.mod_lt _ (by decide)
  have narrow : b.price < 4294967296 := by
    have eq := Outcome.value.inj (other.symm.trans paid)
    have := Fare.bounded xs b.live
    simp only [Fare.answer,ite_eq_right (show ¬ (cap > 1048576 ∨ b.live > cap) by omega)] at eq
    omega
  apply inputs (t:=afterFeed cached m cap n b)
  · rw [length,size,used]
    have initialEq : initial (start n cap b.input.length).r Quoted.feed.params 0 =
        initial (fun i => (arguments b.input.length cap n)[i]?.getD 0) Quoted.feed.params 0 := by
      change initial _ [.view 0,.edit 1,.scalar 2] 0 = initial _ [.view 0,.edit 1,.scalar 2] 0
      simp [initial,arguments,start,word]
    rw [initialEq] at out
    cases cached
    · exact leafCall source_feed _ _ _ [] _ rfl _ _ (decide_eq_true wide) out
    · exact leafCall source_refill _ _ _ [] _ rfl _ _ (decide_eq_true wide) out
  · rw [size,low]
    exact leafCall source_fare (edited m b) _ [] (afterFeed cached m cap n b).events
      [8192,cap,b.live] rfl [] b.price (decide_eq_true narrow) result

#print axioms raw
end Settle
