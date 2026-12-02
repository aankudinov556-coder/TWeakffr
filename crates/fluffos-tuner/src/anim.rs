//! Animation helpers. The app has one easing curve and one entrance
//! (fade + a short rise); nothing loops, breathes or bounces.

/// The one easing curve of the app: a close fit of
/// `cubic-bezier(0.22, 1, 0.36, 1)` (quick start, long soft landing).
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(5)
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
    fn ease_is_monotonic_and_never_overshoots() {
        assert!(ease(0.0).abs() < 1e-6);
        assert!((ease(1.0) - 1.0).abs() < 1e-6);
        let mut prev = 0.0;
        for i in 1..=100 {
            let v = ease(i as f32 / 100.0);
            assert!(v >= prev && v <= 1.0, "no overshoot, no bounce");
            prev = v;
        }
        // quick start, long soft landing: most of the way at 40% of the time
        assert!(ease(0.4) > 0.9);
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
