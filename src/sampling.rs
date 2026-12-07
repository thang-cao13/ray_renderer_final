use std::f32::consts::TAU;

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
// Circular aperture sampling
// ----------------------------------------------------

// Generate a uniformly distributed random point
// inside a unit disk.
pub fn sample_unit_disk<R: Rng + ?Sized>(rng: &mut R) -> Vec2 {
    // Square root produces uniform area sampling
    let radius = random_float(rng).sqrt();

    // Random angle between 0 and 2 PI
    let theta = TAU * random_float(rng);

    // Convert polar coordinates to Cartesian coordinates
    Vec2::new(radius * theta.cos(), radius * theta.sin())
}

// ----------------------------------------------------
// Glossy reflection sampling
// ----------------------------------------------------

// Generate a random direction around the ideal
// mirror reflection direction.
pub fn sample_glossy_direction<R: Rng + ?Sized>(
    reflection: glam::Vec3,
    normal: glam::Vec3,
    roughness: f32,
    rng: &mut R,
) -> glam::Vec3 {
    use glam::Vec3;

    let reflection = reflection.normalize();

    // Zero roughness gives a perfect mirror
    if roughness <= 0.0 {
        return reflection;
    }

    // Choose an axis that is not parallel
    // to the reflection direction.
    let helper = if reflection.y.abs() < 0.99 {
        Vec3::Y
    } else {
        Vec3::X
    };

    // Construct an orthonormal coordinate system
    // around the ideal reflection direction.
    let tangent = helper.cross(reflection).normalize();

    let bitangent = reflection.cross(tangent).normalize();

    // Sample a random point inside a unit disk
    let sample = sample_unit_disk(rng);

    // Perturb the ideal reflection direction
    let direction =
        (reflection + roughness * sample.x * tangent + roughness * sample.y * bitangent)
            .normalize();

    // Prevent reflected rays from entering
    // the surface.
    if direction.dot(normal) <= 0.0 {
        reflection
    } else {
        direction
    }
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

    // Test that aperture samples remain inside
    // the unit disk.
    #[test]
    fn test_unit_disk_range() {
        let mut rng = StdRng::seed_from_u64(42);

        for _ in 0..1000 {
            let sample = sample_unit_disk(&mut rng);

            assert!(sample.length_squared() <= 1.0 + 1e-6);
        }
    }

    // Test reproducible aperture sampling
    #[test]
    fn test_disk_reproducibility() {
        let mut rng1 = StdRng::seed_from_u64(42);
        let mut rng2 = StdRng::seed_from_u64(42);

        assert_eq!(sample_unit_disk(&mut rng1), sample_unit_disk(&mut rng2),);
    }

    // Uniform disk sampling should have
    // an average squared radius near 0.5.
    #[test]
    fn test_disk_distribution() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut sum = 0.0;
        let count = 10000;

        for _ in 0..count {
            let sample = sample_unit_disk(&mut rng);

            sum += sample.length_squared();
        }

        let average = sum / count as f32;

        assert!((average - 0.5).abs() < 0.02);
    }

    // Test perfect mirror sampling
    #[test]
    fn test_mirror_direction() {
        use glam::Vec3;

        let mut rng = StdRng::seed_from_u64(42);

        let direction = sample_glossy_direction(Vec3::Y, Vec3::Y, 0.0, &mut rng);

        assert_eq!(direction, Vec3::Y);
    }

    // Test that glossy directions are normalized
    // and remain above the surface.
    #[test]
    fn test_glossy_direction() {
        use glam::Vec3;

        let mut rng = StdRng::seed_from_u64(42);

        for _ in 0..1000 {
            let direction = sample_glossy_direction(Vec3::Y, Vec3::Y, 0.5, &mut rng);

            assert!((direction.length() - 1.0).abs() < 1e-5);

            assert!(direction.dot(Vec3::Y) > 0.0);
        }
    }

    // Test that roughness changes the direction
    #[test]
    fn test_glossy_variation() {
        use glam::Vec3;

        let mut rng = StdRng::seed_from_u64(42);

        let first = sample_glossy_direction(Vec3::Y, Vec3::Y, 0.5, &mut rng);

        let second = sample_glossy_direction(Vec3::Y, Vec3::Y, 0.5, &mut rng);

        assert_ne!(first, second);
    }
}
