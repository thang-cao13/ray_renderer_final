use glam::{Mat4, Vec3};
use std::fmt;

// Ray structure
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

// Ray methods
impl Ray {
    // Constructor
    pub fn new(origin: Vec3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }

    // Return the ray origin
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    // Return the ray direction
    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    // Calculate a point along the ray
    // P(t) = origin + t * direction
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    // Transform a ray using a 4x4 matrix
    pub fn transform(&self, matrix: Mat4) -> Ray {
        let new_origin = matrix.transform_point3(self.origin);

        let new_direction = matrix.transform_vector3(self.direction);

        Ray::new(new_origin, new_direction)
    }
}

// Display ray information
impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Ray origin: {}, direction: {}",
            self.origin, self.direction
        )
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    // Test creating a ray
    #[test]
    fn test_new_ray() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);

        let ray = Ray::new(origin, direction);

        assert_eq!(ray.origin(), origin);
        assert_eq!(ray.direction(), direction);
    }

    // Test ray origin
    #[test]
    fn test_origin() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::Y);

        assert_eq!(ray.origin(), Vec3::new(1.0, 2.0, 3.0));
    }

    // Test ray direction
    #[test]
    fn test_direction() {
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0));

        assert_eq!(ray.direction(), Vec3::Y);
    }

    // Test calculating a point along a ray
    #[test]
    fn test_at() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 0.0, -1.0));

        let point = ray.at(2.0);

        assert_eq!(point, Vec3::new(3.0, 2.0, 1.0));
    }

    // Test ray transformation
    #[test]
    fn test_transform() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::Y);

        let matrix = Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0));

        let transformed = ray.transform(matrix);

        assert_eq!(transformed.origin(), Vec3::new(6.0, 2.0, 3.0));

        assert_eq!(transformed.direction(), Vec3::Y);
    }

    // Test scaling preserves ray parameterization
    #[test]
    fn test_transform_scale() {
        let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::X);

        let matrix = Mat4::from_scale(Vec3::splat(2.0));

        let transformed = ray.transform(matrix);

        assert_eq!(transformed.origin(), Vec3::new(2.0, 0.0, 0.0));

        assert_eq!(transformed.direction(), Vec3::new(2.0, 0.0, 0.0));

        assert_eq!(transformed.at(3.0), matrix.transform_point3(ray.at(3.0)));
    }

    // Test Display formatting
    #[test]
    fn test_display() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));

        let output = format!("{}", ray);

        assert_eq!(output, "Ray origin: [1, 2, 3], direction: [4, 5, 6]");
    }
}
