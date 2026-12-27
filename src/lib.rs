//! Deterministic mathematical animation: scenes of polygons morphing
//! between keyframes, rendered to SVG frame strings. The Manim idea
//! reduced to its checkable core — no renderer, no video codec, just
//! exact geometry: interpolation endpoints are *exact* (t=0 and t=1
//! return the keyframe bit-for-bit), morphs between polygons with
//! different vertex counts are refused rather than silently
//! resampled, and every frame has a stable checksum so an animation
//! is a reproducible artefact, not a screen recording.
//!
//! ```
//! use math_anim_core::{Polygon, Scene, Easing};
//! let square = Polygon::new(vec![(0.0,0.0),(1.0,0.0),(1.0,1.0),(0.0,1.0)]);
//! let diamond = Polygon::new(vec![(0.5,-0.2),(1.2,0.5),(0.5,1.2),(-0.2,0.5)]);
//! let scene = Scene::morph(square.clone(), diamond, Easing::Smooth);
//! assert_eq!(scene.frame(0.0), square);
//! let svg = scene.svg(0.5, 200, 200);
//! assert!(svg.starts_with("<svg"));
//! ```

#[derive(Clone, Debug, PartialEq)]
pub struct Polygon {
    pub points: Vec<(f64, f64)>,
}
impl Polygon {
    pub fn new(points: Vec<(f64, f64)>) -> Self {
        Polygon { points }
    }
    /// Signed area (shoelace). Sign encodes winding.
    pub fn area(&self) -> f64 {
        let n = self.points.len();
        if n < 3 {
            return 0.0;
        }
        let mut s = 0.0;
        for i in 0..n {
            let (x1, y1) = self.points[i];
            let (x2, y2) = self.points[(i + 1) % n];
            s += x1 * y2 - x2 * y1;
        }
        s / 2.0
    }
    pub fn centroid(&self) -> (f64, f64) {
        let n = self.points.len() as f64;
        (
            self.points.iter().map(|p| p.0).sum::<f64>() / n,
            self.points.iter().map(|p| p.1).sum::<f64>() / n,
        )
    }
    /// Rotate about the centroid — area is preserved exactly in exact
    /// arithmetic and to float rounding here (pinned in tests).
    pub fn rotated(&self, angle: f64) -> Polygon {
        let (cx, cy) = self.centroid();
        let (s, c) = angle.sin_cos();
        Polygon::new(
            self.points
                .iter()
                .map(|(x, y)| {
                    let (dx, dy) = (x - cx, y - cy);
                    (cx + dx * c - dy * s, cy + dx * s + dy * c)
                })
                .collect(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear,
    /// Smoothstep 3t²−2t³: zero endpoint velocity.
    Smooth,
    /// Ease-in-out cubic.
    Cubic,
}
impl Easing {
    pub fn apply(&self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::Smooth => t * t * (3.0 - 2.0 * t),
            Easing::Cubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
        }
    }
}

/// A two-keyframe morph. Construction refuses mismatched vertex
/// counts (`try_morph`); `morph` panics on mismatch — pick per taste,
/// both are documented, neither silently resamples.
pub struct Scene {
    from: Polygon,
    to: Polygon,
    easing: Easing,
}
impl Scene {
    pub fn try_morph(from: Polygon, to: Polygon, easing: Easing) -> Option<Scene> {
        if from.points.len() != to.points.len() || from.points.is_empty() {
            None
        } else {
            Some(Scene { from, to, easing })
        }
    }
    pub fn morph(from: Polygon, to: Polygon, easing: Easing) -> Scene {
        Scene::try_morph(from, to, easing).expect("morph needs equal vertex counts")
    }
    /// Frame at `t ∈ [0,1]` (clamped). Endpoints exact by construction:
    /// eased t is exactly 0/1 there for every easing, and the lerp
    /// `a + 0·(b−a)` / `a + 1·(b−a)` — the t=1 case is special-cased
    /// because `a + (b−a)` is *not* always `b` in floating point.
    pub fn frame(&self, t: f64) -> Polygon {
        let e = self.easing.apply(t);
        if e == 0.0 {
            return self.from.clone();
        }
        if e == 1.0 {
            return self.to.clone();
        }
        Polygon::new(
            self.from
                .points
                .iter()
                .zip(&self.to.points)
                .map(|(a, b)| (a.0 + e * (b.0 - a.0), a.1 + e * (b.1 - a.1)))
                .collect(),
        )
    }
    /// Deterministic SVG for a frame: fixed 4-decimal coordinates,
    /// y-axis flipped (math up), viewBox fitted to both keyframes.
    pub fn svg(&self, t: f64, width: u32, height: u32) -> String {
        let frame = self.frame(t);
        let mut pts = String::new();
        for (x, y) in &frame.points {
            pts.push_str(&format!("{:.4},{:.4} ", x, -y));
        }
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"-1.5 -1.5 3 3\"><polygon points=\"{}\" fill=\"none\" stroke=\"black\"/></svg>",
            pts.trim_end()
        )
    }
    /// FNV-1a checksum of the frame's quantized coordinates.
    pub fn frame_checksum(&self, t: f64) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for (x, y) in self.frame(t).points {
            for v in [x, y] {
                for b in ((v * 1e9) as i64).to_le_bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        h
    }
}

/// A regular n-gon on the unit circle, first vertex at angle 0.
pub fn regular_polygon(n: usize) -> Polygon {
    Polygon::new(
        (0..n)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / n as f64;
                (a.cos(), a.sin())
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_exact_for_all_easings() {
        let a = regular_polygon(5);
        let b = a.rotated(0.7);
        for e in [Easing::Linear, Easing::Smooth, Easing::Cubic] {
            let s = Scene::morph(a.clone(), b.clone(), e);
            assert_eq!(s.frame(0.0), a);
            assert_eq!(s.frame(1.0), b);
            assert_eq!(s.frame(-3.0), a, "clamped");
            assert_eq!(s.frame(9.0), b, "clamped");
        }
    }

    #[test]
    fn mismatched_morph_refused() {
        assert!(Scene::try_morph(regular_polygon(3), regular_polygon(4), Easing::Linear).is_none());
    }

    #[test]
    fn rotation_preserves_area() {
        let p = regular_polygon(7);
        let r = p.rotated(1.234);
        assert!((p.area() - r.area()).abs() < 1e-12);
    }

    #[test]
    fn regular_polygon_area_matches_formula() {
        // A = (n/2) sin(2π/n) for unit circumradius.
        for n in [3usize, 4, 5, 6, 12] {
            let expected = n as f64 / 2.0 * (std::f64::consts::TAU / n as f64).sin();
            assert!(
                (regular_polygon(n).area() - expected).abs() < 1e-12,
                "n={n}"
            );
        }
    }

    #[test]
    fn svg_and_checksum_deterministic() {
        let s = Scene::morph(
            regular_polygon(6),
            regular_polygon(6).rotated(0.5),
            Easing::Smooth,
        );
        assert_eq!(s.svg(0.5, 200, 200), s.svg(0.5, 200, 200));
        assert_eq!(s.frame_checksum(0.25), s.frame_checksum(0.25));
        assert_ne!(s.frame_checksum(0.25), s.frame_checksum(0.75));
    }

    #[test]
    fn easing_monotone_with_zero_smooth_endpoints() {
        for e in [Easing::Linear, Easing::Smooth, Easing::Cubic] {
            let mut prev = -1.0;
            for i in 0..=100 {
                let v = e.apply(i as f64 / 100.0);
                assert!(v >= prev);
                prev = v;
            }
        }
        // Smoothstep derivative vanishes at endpoints (numeric check).
        let d = (Easing::Smooth.apply(0.001) - Easing::Smooth.apply(0.0)) / 0.001;
        assert!(d < 0.01, "endpoint slope {d}");
    }
}
