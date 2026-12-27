# math-anim-core

**Deterministic mathematical animation: exact-endpoint morphs to SVG.** Zero dependencies, MIT, edition 2021.

Scenes of polygons morphing between keyframes, rendered to deterministic SVG frame strings. The Manim idea reduced to its checkable core: endpoints exact bit-for-bit (t=1 special-cased — `a + (b−a)` is not always `b` in floating point), mismatched vertex counts refused instead of silently resampled, every frame checksummed so an animation is a reproducible artefact.

## Why this exists (documented absence)

TRENDING-SCOUT #18 (2026-12-27): Python Manim class; Rust `bevy_manim` dead 2021, `manim` search top 75 downloads. Name `math-anim-core` 404 crates.io + GitHub 2026-12-27.

## Use

```rust
use math_anim_core::{regular_polygon, Scene, Easing};
let a = regular_polygon(6);
let scene = Scene::morph(a.clone(), a.rotated(0.5), Easing::Smooth);
let svg = scene.svg(0.5, 200, 200);
assert_eq!(scene.frame(0.0), a); // exact
```

Full API in the crate docs (`cargo doc`); runnable proving ground in
`examples/proving.rs`.

## Near-miss routing — when this is the wrong crate

- Want video/LaTeX/3D? Manim proper. This is the deterministic geometry core a renderer can sit on.
- Want plotting? Sibling `plot-grammar` (layered spec → SVG); this crate is time/morph, that one is data/axes.
- Want easing only? It's 20 lines here; take them.

## What it goes with

`plot-grammar` (figure layer), `rational-rotations` (exact-geometry sibling), textbook proving-ground figures across the fleet.

## Honest limitations

Polygons only; vertex correspondence is the caller's problem (no shape matching/resampling — refusal instead). SVG viewBox is fixed [-1.5,1.5]². Area is not conserved under morph (measured dip below) — linear interpolation shrinks rotating shapes; that is geometry, stated, not hidden.

## Proving ground (measured, not claimed)

Hexagon rotated π/6, smoothstep: area 2.598076 → 2.424038 at t=0.5 (−6.7% dip, the known linear-morph shrink) → 2.598076; endpoints_exact=true; frame checksums identical Thor/ProArt.

Reproduce: `cargo run --release --example proving`. Numbers above are
from that command on Thor (aarch64) and ProArt (x86_64), 2026-12-27;
checksums identical across architectures where printed.

## Help improve it

The limitations list is the roadmap, in order. Issues/PRs welcome —
especially a failing case for the contract in `CONTRACT.md`: a
counterexample is worth more than a feature. If you build on this,
the synergy notes in SuperInstance/synergy-brainstorming record how
it composes with the certificates-and-honesty family.

## License

MIT. Not yet on crates.io at first push; the publish sequencer owns
registry publication and the manifest version will match the
registry when it lands.
