use glam::{Mat4, Vec2, Vec3};

use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{BaseShape, Hit, Shape};

// Infinite plane represented by local y = 0
pub struct Plane {
    pub base: BaseShape,
}

impl Plane {
    // Constructor
    pub fn new(transform: Mat4, material: Material) -> Plane {
        Plane {
            base: BaseShape::new(transform, material),
        }
    }
}

// Implement the Shape trait for Plane
impl Shape for Plane {
    // Find the intersection with the plane
    fn hit(&self, ray: &Ray) -> Option<Hit> {
        // Transform the ray into local coordinates
        let inverse = self.base.transform.inverse();
        let local_ray = ray.transform(inverse);

        // The canonical plane lies at y = 0
        let origin = local_ray.origin();
        let direction = local_ray.direction();

        // Check whether the ray is parallel to the plane
        let denominator = direction.y;

        if denominator.abs() < 1e-6 {
            return None;
        }

        // Solve origin.y + t * direction.y = 0
        let t = -origin.y / denominator;

        // Reject intersections behind the ray origin
        if t <= 0.001 {
            return None;
        }

        // Intersection point in local coordinates
        let local_point = local_ray.at(t);

        // Transform the point into world coordinates
        let world_point = self.base.transform.transform_point3(local_point);

        // Canonical plane normal points upward
        let local_normal = Vec3::Y;

        // Transform normals using inverse transpose
        let normal_matrix = inverse.transpose();

        let mut world_normal = normal_matrix.transform_vector3(local_normal).normalize();

        // Make normal face the incoming ray
        if world_normal.dot(ray.direction()) > 0.0 {
            world_normal = -world_normal;
        }

        Some(Hit {
            t,
            point: world_point,
            normal: world_normal,
            material: self.base.material.clone(),
            shape_index: None,
            uv: Vec2::ZERO,
        })
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    fn test_material() -> Material {
        Material::new(Vec3::new(0.6, 0.6, 0.6), Vec3::splat(0.2), 16.0)
    }

    // Test creating a plane
    #[test]
    fn test_plane_new() {
        let plane = Plane::new(Mat4::IDENTITY, test_material());

        assert_eq!(plane.base.transform, Mat4::IDENTITY);
        assert_eq!(plane.base.material.diffuse, Vec3::new(0.6, 0.6, 0.6));
    }

    // Test a ray hitting the plane from above
    #[test]
    fn test_plane_hit_from_above() {
        let plane = Plane::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::NEG_Y);

        let hit = plane.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);
        assert!((hit.point - Vec3::ZERO).length() < 1e-5);
        assert!((hit.normal - Vec3::Y).length() < 1e-5);
        assert_eq!(hit.uv, Vec2::ZERO);
    }

    // Test a ray hitting the plane from below
    #[test]
    fn test_plane_hit_from_below() {
        let plane = Plane::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, -2.0, 0.0), Vec3::Y);

        let hit = plane.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);
        assert!((hit.normal - Vec3::NEG_Y).length() < 1e-5);
    }

    // Test a ray parallel to the plane
    #[test]
    fn test_parallel_ray() {
        let plane = Plane::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::X);

        assert!(plane.hit(&ray).is_none());
    }

    // Test an intersection behind the ray
    #[test]
    fn test_plane_miss_behind() {
        let plane = Plane::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::Y);

        assert!(plane.hit(&ray).is_none());
    }

    // Test a translated plane
    #[test]
    fn test_translated_plane() {
        let plane = Plane::new(
            Mat4::from_translation(Vec3::new(0.0, -1.0, 0.0)),
            test_material(),
        );

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::NEG_Y);

        let hit = plane.hit(&ray).unwrap();

        assert!((hit.t - 3.0).abs() < 1e-5);
        assert!((hit.point - Vec3::new(0.0, -1.0, 0.0)).length() < 1e-5);
    }

    // Test a rotated plane
    #[test]
    fn test_rotated_plane() {
        let plane = Plane::new(
            Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2),
            test_material(),
        );

        let ray = Ray::new(Vec3::new(-2.0, 0.0, 0.0), Vec3::X);

        let hit = plane.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);
        assert!((hit.point - Vec3::ZERO).length() < 1e-5);
        assert!((hit.normal - Vec3::NEG_X).length() < 1e-5);
    }
}
