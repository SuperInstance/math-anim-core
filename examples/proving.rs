use math_anim_core::*;
fn main() {
    let a = regular_polygon(6);
    let b = a.rotated(std::f64::consts::PI / 6.0);
    let s = Scene::morph(a.clone(), b.clone(), Easing::Smooth);
    for i in 0..=4 {
        let t = i as f64 / 4.0;
        println!(
            "t={t:.2} area={:.6} checksum={:016x}",
            s.frame(t).area(),
            s.frame_checksum(t)
        );
    }
    println!(
        "endpoints_exact={} svg_len={}",
        s.frame(0.0) == a && s.frame(1.0) == b,
        s.svg(0.5, 200, 200).len()
    );
}
