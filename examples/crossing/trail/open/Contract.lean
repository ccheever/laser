-- @ref LLP 0049.017.011#checking-the-consumer-once
import Public
namespace Trail
open ArmBlock Laser.Portable
variable [binding : Binding]

namespace Fare
class Verified [Binding] : Prop where
  runReader : ∀ {e : Env} {s : State} {p c n : Nat} {xs : Nat → Nat},
    clean e s → e.origin = reader.origin → Edit.Slot e [] → s.r 0 = p →
    W (s.r 1) = c → W (s.r 2) = n → storage e p c n xs →
    e.origin = reader.origin ∧ Edit.Slot e [] ∧
    run e.read (3*n+5) (initial s.r reader.source.params 0) reader.source.body =
        .value (answer xs c n) ∧
    ∃ k t, Edit.Runs reader.words e 0 s [] k t ∧ fetch reader.words k = some .ret ∧
      t.r 0 = 0 ∧ t.result = some (answer xs c n) ∧ reader.frame.kept s t

abbrev agrees [Verified] {e s p c n xs}
    (ok : clean e s) (atImage : e.origin = reader.origin)
    (slot : Edit.Slot e []) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :=
  Verified.runReader ok atImage slot src len used free
end Fare

namespace Feed
-- The client needs the provider's behavior through RET. No PC,
-- loop shape, private register or proof tactic crosses this boundary.
def returned (test : Nat → State → Bool) (e : Env) (s : State) (b : Nat) (w : Writes) (x : Nat) :=
  Wide.Matches writer.source writer.words writer.frame (fun u => test x u = true) e s b w x

structure Epilogue [Binding] where
  test : Nat → State → Bool
  success : ∀ {a e s n}, args a e s → W (s.r 4) = n → Slot e → Loans a e →
    accessible a e.read n →
    ∃ b w i j, b ≤ budget a 0 + 3 ∧ i ≤ a.len ∧
      returned test e s b w (pack i j) ∧ Wide.inside a.ptr a.cap w = true ∧
      accessible a (Edit.replay e w).read j
  failure : ∀ {a e s n}, args a e s → W (s.r 4) = n → Slot e →
    (a.cap > 1048576 ∨ n > a.cap) → returned test e s 2 [] 18446744073709551615

abbrev agrees (ep : Epilogue) := returned ep.test
abbrev valid (ep : Epilogue) {a e s n} := ep.success (a:=a) (e:=e) (s:=s) (n:=n)
abbrev reject (ep : Epilogue) {a e s n} := ep.failure (a:=a) (e:=e) (s:=s) (n:=n)
end Feed
end Trail
