-- @ref LLP 0049.017.014#chunk-contracts
import OfferISA
import Witness

namespace InstalledPair
open StageISA StageISA.Example O2.ISA
set_option maxHeartbeats 2400000
set_option maxRecDepth 15000

local macro "word" : tactic =>
  `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

theorem single : Checked WideFeed.image := by
  refine ⟨by decide,executes ?_ (wide ?_ ?_) ?_ ?_ ?_⟩
  all_goals first | word | constructor <;> word

theorem paired : Checked SplitFeed.image := by
  refine ⟨by decide,executes ?_ (split ?_ ?_) ?_ ?_ ?_⟩
  all_goals first | word | constructor <;> word

theorem first : Fetch WideFeed.image SplitFeed.image WideFeed.image := by decide
theorem second : Fetch WideFeed.image SplitFeed.image SplitFeed.image := by decide

#print axioms single
#print axioms paired
#print axioms first
#print axioms second

abbrev Both := End WideFeed.image SplitFeed.image

theorem casesChecked :
    Both WideFeed.image WideFeed.image ∧ Both WideFeed.image SplitFeed.image ∧
    Both SplitFeed.image WideFeed.image ∧ Both SplitFeed.image SplitFeed.image :=
  ⟨linked single single first first,linked single paired first second,
   linked paired single second first,linked paired paired second second⟩

#print axioms casesChecked
#print axioms StageISA.pair
#print axioms StageISA.Sent.unique
#print axioms StageISA.installed
#print axioms StageISA.checks
#print axioms StageISA.executes
#print axioms StageISA.Example.submit
#print axioms StageISA.Example.linked

end InstalledPair
