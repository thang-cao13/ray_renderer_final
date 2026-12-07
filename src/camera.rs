use glam::{Vec2, Vec3};

use crate::ray::Ray;

// ----------------------------------------------------
// Camera structure
// ----------------------------------------------------

#[derive(Clone, Debug)]
pub struct Camera {
    // Camera position
    origin: Vec3,

    // Camera coordinate system
    u: Vec3,
    v: Vec3,
    w: Vec3,

    // Perspective viewport
    horizontal: Vec3,
    vertical: Vec3,
    lower_left: Vec3,

    // Thin-lens camera properties
    pub aperture_radius: f32,
    pub focus_distance: f32,
}

impl Camera {
    // ------------------------------------------------
    // Constructor: Perspective pinhole camera
    // ------------------------------------------------

    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Camera {
        // Convert field of view to radians
        let theta = vfov_deg.to_radians();

        let h = (theta * 0.5).tan();

        // Viewport dimensions at distance 1
        let viewport_h = 2.0 * h;
        let viewport_w = aspect * viewport_h;

        // Right-handed camera coordinate system
        // The camera looks along negative w.
        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        // Construct the perspective viewport
        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;

        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;

        Camera {
            origin: eye,
            u,
            v,
            w,
            horizontal,
            vertical,
            lower_left,

            // Zero aperture gives a pinhole camera
            aperture_radius: 0.0,

            // Default focus distance
            focus_distance: (target - eye).length(),
        }
    }

    // ------------------------------------------------
    // Original perspective ray
    // ------------------------------------------------

    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        // Point on the viewport
        let point = self.lower_left + s * self.horizontal + t * self.vertical;

        // All pinhole rays originate from the eye
        Ray::new(self.origin, (point - self.origin).normalize())
    }

    // ------------------------------------------------
    // Configure depth of field
    // ------------------------------------------------

    pub fn with_depth_of_field(mut self, aperture_radius: f32, focus_distance: f32) -> Camera {
        assert!(aperture_radius.is_finite());
        assert!(focus_distance.is_finite());

        assert!(aperture_radius >= 0.0);
        assert!(focus_distance > 0.0);

        self.aperture_radius = aperture_radius;
        self.focus_distance = focus_distance;

        self
    }

    // ------------------------------------------------
    // Calculate focus distance to a world-space point
    // ------------------------------------------------

    pub fn focus_distance_to(&self, point: Vec3) -> f32 {
        // Camera forward direction
        let forward = -self.w;

        // Project the point onto the camera's
        // forward axis to obtain its depth.
        (point - self.origin).dot(forward)
    }

    // ------------------------------------------------
    // Thin-lens camera ray
    // ------------------------------------------------

    pub fn get_sampled_ray(&self, s: f32, t: f32, lens_sample: Vec2) -> Ray {
        // Preserve the original pinhole behavior
        // when depth of field is disabled.
        if self.aperture_radius == 0.0 {
            return self.get_ray(s, t);
        }

        // Generate the original perspective ray
        let pinhole_ray = self.get_ray(s, t);

        // Camera forward direction
        let forward = -self.w;

        // ------------------------------------------------
        // Find the intersection with the focus plane
        // ------------------------------------------------

        let denominator = pinhole_ray.direction().dot(forward);

        let focus_t = self.focus_distance / denominator;

        let focus_point = pinhole_ray.at(focus_t);

        // ------------------------------------------------
        // Sample a position on the circular aperture
        // ------------------------------------------------

        let lens_offset = self.aperture_radius * (lens_sample.x * self.u + lens_sample.y * self.v);

        let lens_origin = self.origin + lens_offset;

        // ------------------------------------------------
        // Generate a ray toward the focus point
        // ------------------------------------------------

        let direction = (focus_point - lens_origin).normalize();

        Ray::new(lens_origin, direction)
    }
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn test_camera() -> Camera {
        Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0)
    }

    // Test camera initialization
    #[test]
    fn test_camera_new() {
        let camera = test_camera();

        assert_eq!(camera.origin, Vec3::new(0.0, 0.0, 5.0));

        assert_eq!(camera.aperture_radius, 0.0);

        assert!((camera.focus_distance - 5.0).abs() < 1e-5);
    }

    // Test the camera's center ray
    #[test]
    fn test_center_ray() {
        let camera = test_camera();

        let ray = camera.get_ray(0.5, 0.5);

        assert!((ray.direction() - Vec3::NEG_Z).length() < 1e-5);
    }

    // Test that the camera basis is orthonormal
    #[test]
    fn test_camera_basis() {
        let camera = test_camera();

        assert!(camera.u.dot(camera.v).abs() < 1e-5);
        assert!(camera.u.dot(camera.w).abs() < 1e-5);
        assert!(camera.v.dot(camera.w).abs() < 1e-5);

        assert!((camera.u.length() - 1.0).abs() < 1e-5);
        assert!((camera.v.length() - 1.0).abs() < 1e-5);
        assert!((camera.w.length() - 1.0).abs() < 1e-5);
    }

    // Test configuring depth of field
    #[test]
    fn test_depth_of_field_configuration() {
        let camera = test_camera().with_depth_of_field(0.5, 8.0);

        assert_eq!(camera.aperture_radius, 0.5);
        assert_eq!(camera.focus_distance, 8.0);
    }

    // Test that zero aperture preserves
    // the original pinhole ray.
    #[test]
    fn test_zero_aperture() {
        let camera = test_camera().with_depth_of_field(0.0, 5.0);

        let pinhole_ray = camera.get_ray(0.3, 0.7);

        let sampled_ray = camera.get_sampled_ray(0.3, 0.7, Vec2::new(0.5, -0.5));

        assert_eq!(pinhole_ray.origin(), sampled_ray.origin(),);

        assert_eq!(pinhole_ray.direction(), sampled_ray.direction(),);
    }

    // Test that aperture sampling changes
    // the origin of the camera ray.
    #[test]
    fn test_aperture_ray_origin() {
        let camera = test_camera().with_depth_of_field(0.5, 5.0);

        let ray = camera.get_sampled_ray(0.5, 0.5, Vec2::new(1.0, 0.0));

        let expected = Vec3::new(0.5, 0.0, 5.0);

        assert!((ray.origin() - expected).length() < 1e-5);
    }

    // Test calculating the focus distance
    #[test]
    fn test_focus_distance_to() {
        let camera = test_camera();

        let distance = camera.focus_distance_to(Vec3::new(2.0, 1.0, -3.0));

        assert!((distance - 8.0).abs() < 1e-5);
    }

    // Test that rays from different aperture positions
    // converge at the same focus point.
    #[test]
    fn test_focus_convergence() {
        let camera = test_camera().with_depth_of_field(0.5, 5.0);

        let ray1 = camera.get_sampled_ray(0.5, 0.5, Vec2::new(-0.8, 0.0));

        let ray2 = camera.get_sampled_ray(0.5, 0.5, Vec2::new(0.8, 0.0));

        let t1 = -ray1.origin().z / ray1.direction().z;

        let t2 = -ray2.origin().z / ray2.direction().z;

        let point1 = ray1.at(t1);
        let point2 = ray2.at(t2);

        assert!((point1 - point2).length() < 1e-5);

        assert!(point1.length() < 1e-5);
    }

    // Test convergence for an off-center pixel
    #[test]
    fn test_off_center_focus_convergence() {
        let camera = test_camera().with_depth_of_field(0.5, 5.0);

        let ray1 = camera.get_sampled_ray(0.7, 0.3, Vec2::new(-0.5, 0.2));

        let ray2 = camera.get_sampled_ray(0.7, 0.3, Vec2::new(0.5, -0.2));

        let t1 = -ray1.origin().z / ray1.direction().z;

        let t2 = -ray2.origin().z / ray2.direction().z;

        assert!((ray1.at(t1) - ray2.at(t2)).length() < 1e-5);
    }
}
