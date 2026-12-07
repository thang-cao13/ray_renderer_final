use glam::Vec3;

use crate::ray::Ray;

// Perspective camera
pub struct Camera {
    origin: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    // Create a perspective camera
    pub fn new(eye: Vec3, look_at: Vec3, up: Vec3, fov_degrees: f32, aspect_ratio: f32) -> Camera {
        // Convert field of view to radians
        let theta = fov_degrees.to_radians();

        let half_height = (theta / 2.0).tan();
        let half_width = aspect_ratio * half_height;

        // Camera coordinate system
        let w = (eye - look_at).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        // Viewport dimensions
        let horizontal = 2.0 * half_width * u;
        let vertical = 2.0 * half_height * v;

        // Lower-left corner of the viewport
        let lower_left = eye - half_width * u - half_height * v - w;

        Camera {
            origin: eye,
            lower_left,
            horizontal,
            vertical,
        }
    }

    // Generate a ray through normalized image coordinates
    // s and t range from 0 to 1
    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        let direction = self.lower_left + s * self.horizontal + t * self.vertical - self.origin;

        Ray::new(self.origin, direction.normalize())
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_center_ray() {
        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 90.0, 1.0);

        let ray = camera.get_ray(0.5, 0.5);

        assert_eq!(ray.origin(), Vec3::new(0.0, 0.0, 5.0));

        assert!((ray.direction() - Vec3::NEG_Z).length() < 1e-5);
    }

    #[test]
    fn test_camera_ray_normalized() {
        let camera = Camera::new(
            Vec3::new(0.0, 1.0, 5.0),
            Vec3::ZERO,
            Vec3::Y,
            45.0,
            16.0 / 9.0,
        );

        let ray = camera.get_ray(0.25, 0.75);

        assert!((ray.direction().length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_camera_looks_at_target() {
        let eye = Vec3::new(3.0, 2.0, 5.0);
        let target = Vec3::new(0.0, 1.0, 0.0);

        let camera = Camera::new(eye, target, Vec3::Y, 45.0, 16.0 / 9.0);

        let ray = camera.get_ray(0.5, 0.5);
        let expected = (target - eye).normalize();

        assert!((ray.direction() - expected).length() < 1e-5);
    }
}
