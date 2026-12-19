-- @ref LLP 0049.019.007#trail-caller
import BridgeCalls
import Forward
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- Only input rights, placement and the entry ABI are given by the
-- client. The intermediate register state is computed from caller.ops.
theorem through {a : Views} {e : Env} {s : State} {base n : Nat} {area : Area}
    (entry : args a e s) (count : W (s.r 4) = n)
    (frame : ReturnLink s) (aligned : base%16 = 0)
    (ptr : a.ptr < 18446744073709551616)
    (out : e.output+16 ≤ 18446744073709551616)
    (slot : Slot e) (loan : Loans a e) (second : ConsumerSlot a e (e.output+8))
    (mem : accessible a e.read n)
    (room : Separated caller linkedEntries base (base+16) area)
    (data : ∀ p x, e.read p = some x → area p)
    (buf : ∀ p, a.ptr ≤ p → p%4 = 0 → p+4 ≤ a.ptr+4*a.cap → area p)
    (outArea : area e.output ∧ area (e.output+4) ∧ area (e.output+8)) :
    ∃ (i j b : Nat) (w : Writes) (xs : Nat → Nat) (a1 a2 t : Cpu),
      i ≤ a.len ∧ b ≤ budget a 0 + 3 ∧
      Link.enter base caller.origin caller.ops ⟨s,e.read,base+16,none⟩ = some a1 ∧
      args a e a1.regs ∧ W (a1.regs.r 4) = n ∧ j ≤ a.cap ∧
      agrees delivery e a1.regs b w (pack i j) ∧
      Fare.prefixAt (Edit.replay e w).read a.ptr j xs ∧
      uses a (publishedEnv e w i j (e.output+8)).read e.output (e.output+8) a2.regs ∧
      run (publishedEnv e w i j (e.output+8)).read (3*j+5)
        (initial a2.regs.r reader.source.params 0) reader.source.body =
        .value (Fare.total xs j) ∧
      (∃ u, Leaf area writer a1 u w ∧ delivery.test (pack i j) u.regs = true ∧
        u.mem = (publishedEnv e w i j (e.output+8)).read ∧
        u.regs.r 30 = returnPc caller.origin caller.ops ∧ u.regs.r 0 = 0 ∧
        Link.resume base caller.ops u = some a2 ∧ a2.mem = u.mem ∧
        W (a2.regs.r 2) = j ∧ Leaf area reader a2 t []) ∧
      Recorded caller linkedEntries base area ⟨s,e.read,base+16,none⟩ t [w,[]] ∧
      t.mem = receipt e w i j (e.output+8) (Fare.total xs j) ∧
      stored a e w i j (e.output+8) (Fare.total xs j) ∧
      -- @ref LLP 0049.017.011#following-the-outer-call
      Wide.inside a.ptr a.cap w = true ∧ Reusable a t.mem e.output j ∧ (∀ p x, t.mem p = some x → area p) := by
  let valid := fun i j b w price =>
    i ≤ a.len ∧ b ≤ budget a 0 + 3 ∧ j ≤ a.cap ∧
    (∃ xs, Fare.prefixAt (Edit.replay e w).read a.ptr j xs ∧ price = Fare.total xs j) ∧
    stored a e w i j (e.output+8) price ∧
    Wide.inside a.ptr a.cap w = true ∧ Reusable a (receipt e w i j (e.output+8) price) e.output j
  have step := bridge handoff entry count frame aligned ptr out slot room data outArea valid
  suffices h : ∀ r, args a e r → W (r.r 4) = n →
      ∃ i j b w price, i < 4294967296 ∧ j < 4294967296 ∧
        agrees delivery e r b w (pack i j) ∧ (∀ p x, (p,x) ∈ w → area p) ∧
        valid i j b w price ∧ Reads a e w i j price by
    obtain ⟨i,j,b,w,price,a1,a2,t,⟨le,cost,live,⟨xs,primed,rfl⟩,saved,inside,ready⟩,
      pre,ok,num,agree,readerArgs,portable,leaf,exec,last,access⟩ := step h
    -- @ref LLP 0049.017.011#checking-the-consumer-once
    -- A checked projection need not be definitionally equal to the exit test.
    rw [← handoff.checked] at leaf
    exact ⟨i,j,b,w,xs,a1,a2,t,le,cost,pre,ok,num,live,agree,primed,readerArgs,portable,
      leaf,exec,last,saved,inside,by rw [last]; exact ready,access⟩
  intro r ok used
  obtain ⟨_,_,b,w,i,j,cost,le,both,inside,ready,consume⟩ :=
    Trail.Feed.pair delivery (n:=n) ok used slot loan second mem
  have edits : ∀ p x, (p,x) ∈ w → area p := by
    intro p x hit
    have h := of_decide_eq_true (List.all_eq_true.mp inside (p,x) hit)
    change a.ptr ≤ p ∧ p%4 = 0 ∧ p+4 ≤ a.ptr+4*a.cap at h
    exact buf p h.1 h.2.1 h.2.2
  obtain ⟨_,_,_,xs,primed,_,saved,read⟩ := consume
  have len := loan.len
  have cap := ready.2.1
  have live := ready.2.2.1
  refine ⟨i,j,b,w,Fare.total xs j,by omega,by omega,both,edits,
    ⟨le,cost,live,⟨xs,primed,rfl⟩,saved,inside,reuse saved ready.2⟩,?_⟩
  intro t setup
  obtain ⟨_,_,source,k,u,steps,ret,status,value,kept,_⟩ := read t setup
  exact ⟨source,k,u,steps,ret,status,value,kept⟩

#print axioms through
end Trail.Feed.Charge
