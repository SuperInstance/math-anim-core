# math-anim-core — contract

frame(0) == from and frame(1) == to exactly, for every easing; try_morph returns None on vertex-count mismatch; svg(t) is a deterministic string.

Non-goals and limitations: see README "Honest limitations" —
they are part of the contract, not fine print. A behaviour not
promised here may change in any 0.x release; a behaviour promised
here changing is a bug.
