use glam::Vec2;
use rand::Rng;

// ----------------------------------------------------
// Random sampling
// ----------------------------------------------------

// Generate a random floating-point number in [0, 1)
pub fn random_float<R: Rng + ?Sized>(rng: &mut R) -> f32 {
    rng.random::<f32>()
}

// ----------------------------------------------------
// Jittered stratified sampling
// ----------------------------------------------------

// Generate a random sample inside one subpixel region
pub fn jittered_sample<R: Rng + ?Sized>(
    sample_x: u32,
    sample_y: u32,
    samples_per_axis: u32,
    rng: &mut R,
) -> Vec2 {
    assert!(samples_per_axis > 0);
    assert!(sample_x < samples_per_axis);
    assert!(sample_y < samples_per_axis);

    // Generate random offsets inside the region
    let jitter_x = random_float(rng);
    let jitter_y = random_float(rng);

    // Normalize the sample coordinates to [0, 1)
    let x = (sample_x as f32 + jitter_x) / samples_per_axis as f32;

    let y = (sample_y as f32 + jitter_y) / samples_per_axis as f32;

    Vec2::new(x, y)
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    use rand::SeedableRng;
    use rand::rngs::StdRng;

    // Test random numbers are within [0, 1)
    #[test]
    fn test_random_float_range() {
        let mut rng = StdRng::seed_from_u64(42);

        for _ in 0..1000 {
            let value = random_float(&mut rng);

            assert!(value >= 0.0);
            assert!(value < 1.0);
        }
    }

    // Test jittered samples remain inside the pixel
    #[test]
    fn test_jittered_sample_range() {
        let mut rng = StdRng::seed_from_u64(42);

        let samples_per_axis = 4;

        for y in 0..samples_per_axis {
            for x in 0..samples_per_axis {
                let sample = jittered_sample(x, y, samples_per_axis, &mut rng);

                assert!(sample.x >= 0.0);
                assert!(sample.x < 1.0);

                assert!(sample.y >= 0.0);
                assert!(sample.y < 1.0);
            }
        }
    }

    // Test that each sample remains inside
    // its assigned subpixel region
    #[test]
    fn test_jittered_sample_stratum() {
        let mut rng = StdRng::seed_from_u64(42);

        let n = 4;

        for y in 0..n {
            for x in 0..n {
                let sample = jittered_sample(x, y, n, &mut rng);

                let min_x = x as f32 / n as f32;
                let max_x = (x + 1) as f32 / n as f32;

                let min_y = y as f32 / n as f32;
                let max_y = (y + 1) as f32 / n as f32;

                assert!(sample.x >= min_x);
                assert!(sample.x < max_x);

                assert!(sample.y >= min_y);
                assert!(sample.y < max_y);
            }
        }
    }

    // Test that consecutive samples are different
    #[test]
    fn test_random_jitter() {
        let mut rng = StdRng::seed_from_u64(42);

        let first = jittered_sample(0, 0, 4, &mut rng);

        let second = jittered_sample(0, 0, 4, &mut rng);

        assert_ne!(first, second);
    }

    // Test reproducible sampling with the same seed
    #[test]
    fn test_reproducible_sampling() {
        let mut rng1 = StdRng::seed_from_u64(42);
        let mut rng2 = StdRng::seed_from_u64(42);

        let first = jittered_sample(1, 1, 4, &mut rng1);

        let second = jittered_sample(1, 1, 4, &mut rng2);

        assert_eq!(first, second);
    }

    // Reject an invalid sample count
    #[test]
    #[should_panic]
    fn test_invalid_sample_count() {
        let mut rng = StdRng::seed_from_u64(42);

        jittered_sample(0, 0, 0, &mut rng);
    }
}
