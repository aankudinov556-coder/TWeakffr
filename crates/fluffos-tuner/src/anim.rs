//! Animation helpers: easings, springs and deterministic noise.

/// Cubic ease-out.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Smooth in-out.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Overshooting ease (a little "boing" — used for pops and bounces).
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Damped spring response to a step at t=0: starts at 0, settles at 1.
pub fn spring(t: f32, stiffness: f32, damping: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    1.0 - (-damping * t).exp() * (stiffness * t).cos()
}

/// Damped oscillation that starts at 0 and decays (shake, wobble).
pub fn wobble(t: f32, freq: f32, decay: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    (t * freq * std::f32::consts::TAU).sin() * (-decay * t).exp()
}

/// Deterministic hash → 0..1 (for particles, blink timing...).
pub fn hash01(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x as f32) / (u32::MAX as f32)
}

/// Progress 0..1 of an animation that started at `start` and lasts `dur`.
pub fn progress(now: f64, start: f64, dur: f32) -> f32 {
    if dur <= 0.0 {
        return 1.0;
    }
    (((now - start) as f32) / dur).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easings_hit_endpoints() {
        for f in [ease_out, ease_in_out, ease_out_back] {
            assert!((f(0.0)).abs() < 1e-5);
            assert!((f(1.0) - 1.0).abs() < 1e-5);
        }
        assert!(ease_out_back(0.7) > 1.0, "back easing overshoots");
    }

    #[test]
    fn spring_settles() {
        assert_eq!(spring(0.0, 20.0, 6.0), 0.0);
        assert!((spring(3.0, 20.0, 6.0) - 1.0).abs() < 1e-3);
        assert!(wobble(5.0, 4.0, 3.0).abs() < 1e-3);
    }

    #[test]
    fn hash_is_deterministic_and_spread() {
        assert_eq!(hash01(7), hash01(7));
        let v: Vec<f32> = (0..1000).map(hash01).collect();
        assert!(v.iter().all(|x| (0.0..=1.0).contains(x)));
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        assert!((mean - 0.5).abs() < 0.05, "mean {mean}");
    }

    #[test]
    fn progress_clamps() {
        assert_eq!(progress(10.0, 9.0, 2.0), 0.5);
        assert_eq!(progress(10.0, 0.0, 2.0), 1.0);
        assert_eq!(progress(0.0, 1.0, 2.0), 0.0);
        assert_eq!(progress(0.0, 1.0, 0.0), 1.0);
    }
}
