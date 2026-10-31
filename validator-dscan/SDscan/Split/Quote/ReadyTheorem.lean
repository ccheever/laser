import SDscan.Split.Quote.ReadyStep
import SDscan.Split.Quote.QuoteSaved

/-! [inferred] The actual source quote entry has an initialized saved LR,
whose real payload is the exact caller continuation. The only residual
premise is protection of saved links by other stores.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the saved-return source entry obligation.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem source_ready (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : ReadyInvariant run state := by
  apply source_reachable_induction run (ReadyInvariant run) (initial_ready run) ?_ state reached
  intro state i reached bound pc safe before
  exact ⟨ready_known_step run state i reached bound pc before,
    ready_links_step run stores state i reached bound pc safe before⟩

theorem source_quote_saved (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669)) :
    state.machine.mem.readLE (state.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738) := by
  have initialized := (source_ready run stores state reached).known 3669 (by decide) pc ready_quote
  have value := source_saved_quote_return run stores state reached initialized
  rw [reached.frame run state]
  exact value

#print axioms source_quote_saved
end SDscan.Split.Quote
