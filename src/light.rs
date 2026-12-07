use glam::{Vec2, Vec3};

// ----------------------------------------------------
// Point light
// ----------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub position: Vec3,
    pub intensity: Vec3,
}

impl PointLight {
    // Constructor
    pub fn new(position: Vec3, intensity: Vec3) -> PointLight {
        PointLight {
            position,
            intensity,
        }
    }
}

// ----------------------------------------------------
// Rectangular area light
// ----------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct AreaLight {
    // Center of the rectangular light
    pub center: Vec3,

    // Full horizontal edge vector
    pub edge_u: Vec3,

    // Full vertical edge vector
    pub edge_v: Vec3,

    // RGB light intensity
    pub intensity: Vec3,

    // Number of samples along each axis
    pub samples_per_axis: u32,
}

impl AreaLight {
    // Constructor
    pub fn new(
        center: Vec3,
        edge_u: Vec3,
        edge_v: Vec3,
        intensity: Vec3,
        samples_per_axis: u32,
    ) -> AreaLight {
        assert!(samples_per_axis > 0);

        AreaLight {
            center,
            edge_u,
            edge_v,
            intensity,
            samples_per_axis,
        }
    }

    // Calculate a position on the rectangular light
    // using normalized coordinates between 0 and 1.
    pub fn sample_position(&self, uv: Vec2) -> Vec3 {
        self.center + (uv.x - 0.5) * self.edge_u + (uv.y - 0.5) * self.edge_v
    }

    // Total number of light samples
    pub fn sample_count(&self) -> u32 {
        self.samples_per_axis * self.samples_per_axis
    }
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Test creating a point light
    #[test]
    fn test_point_light_new() {
        let light = PointLight::new(Vec3::new(1.0, 2.0, 3.0), Vec3::ONE);

        assert_eq!(light.position, Vec3::new(1.0, 2.0, 3.0));

        assert_eq!(light.intensity, Vec3::ONE);
    }

    // Create an area light for testing
    fn test_light() -> AreaLight {
        AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::ONE,
            4,
        )
    }

    // Test the center of the rectangular light
    #[test]
    fn test_area_light_center() {
        let light = test_light();

        let position = light.sample_position(Vec2::splat(0.5));

        assert_eq!(position, light.center);
    }

    // Test the first corner
    #[test]
    fn test_area_light_first_corner() {
        let light = test_light();

        let position = light.sample_position(Vec2::ZERO);

        assert_eq!(position, Vec3::new(-2.0, 5.0, -1.0));
    }

    // Test the opposite corner
    #[test]
    fn test_area_light_opposite_corner() {
        let light = test_light();

        let position = light.sample_position(Vec2::ONE);

        assert_eq!(position, Vec3::new(2.0, 5.0, 1.0));
    }

    // Test total sample count
    #[test]
    fn test_area_light_sample_count() {
        let light = test_light();

        assert_eq!(light.sample_count(), 16);
    }

    // Test that zero samples are rejected
    #[test]
    #[should_panic]
    fn test_invalid_sample_count() {
        AreaLight::new(Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::ONE, 0);
    }
}
