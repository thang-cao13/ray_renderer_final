use glam::{Mat4, Vec2, Vec3};

use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{BaseShape, Hit, Shape};

// Finite rectangular plane represented by local y = 0
// Local x and z coordinates range from -0.5 to 0.5
pub struct Rectangle {
    pub base: BaseShape,
}

impl Rectangle {
    // Constructor
    pub fn new(transform: Mat4, material: Material) -> Rectangle {
        Rectangle {
            base: BaseShape::new(transform, material),
        }
    }
}

// Implement the Shape trait for Rectangle
impl Shape for Rectangle {
    // Find the intersection with the rectangle
    fn hit(&self, ray: &Ray) -> Option<Hit> {
        // Transform the ray into local coordinates
        let inverse = self.base.transform.inverse();
        let local_ray = ray.transform(inverse);

        // The canonical rectangle lies at y = 0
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

        // Reject intersections outside the rectangle
        if local_point.x.abs() > 0.5 || local_point.z.abs() > 0.5 {
            return None;
        }

        // Transform the point into world coordinates
        let world_point = self.base.transform.transform_point3(local_point);

        // Canonical rectangle normal points upward
        let local_normal = Vec3::Y;

        // Transform normals using inverse transpose
        let normal_matrix = inverse.transpose();

        let mut world_normal = normal_matrix.transform_vector3(local_normal).normalize();

        // Make normal face the incoming ray
        if world_normal.dot(ray.direction()) > 0.0 {
            world_normal = -world_normal;
        }

        // Calculate normalized texture coordinates
        let uv = Vec2::new(local_point.x + 0.5, local_point.z + 0.5);

        Some(Hit {
            t,
            point: world_point,
            normal: world_normal,
            material: self.base.material.clone(),
            shape_index: None,
            uv,
        })
    }
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Create an emissive material for testing
    fn test_material() -> Material {
        Material::new(Vec3::ZERO, Vec3::ZERO, 1.0).with_emission(Vec3::ONE)
    }

    // Test creating a rectangle
    #[test]
    fn test_rectangle_new() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        assert_eq!(rectangle.base.transform, Mat4::IDENTITY);

        assert_eq!(rectangle.base.material.emission, Vec3::ONE);
    }

    // Test a ray hitting the center
    #[test]
    fn test_rectangle_center_hit() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::NEG_Y);

        let hit = rectangle.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);
        assert!(hit.point.length() < 1e-5);

        assert_eq!(hit.normal, Vec3::Y);

        assert_eq!(hit.uv, Vec2::new(0.5, 0.5));
    }

    // Test a ray hitting from below
    #[test]
    fn test_rectangle_hit_from_below() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, -2.0, 0.0), Vec3::Y);

        let hit = rectangle.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);

        assert_eq!(hit.normal, Vec3::NEG_Y);
    }

    // Test a ray outside the x boundary
    #[test]
    fn test_rectangle_miss_x() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.6, 2.0, 0.0), Vec3::NEG_Y);

        assert!(rectangle.hit(&ray).is_none());
    }

    // Test a ray outside the z boundary
    #[test]
    fn test_rectangle_miss_z() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.6), Vec3::NEG_Y);

        assert!(rectangle.hit(&ray).is_none());
    }

    // Test a ray parallel to the rectangle
    #[test]
    fn test_rectangle_parallel_ray() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::X);

        assert!(rectangle.hit(&ray).is_none());
    }

    // Test an intersection behind the ray origin
    #[test]
    fn test_rectangle_behind_ray() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::Y);

        assert!(rectangle.hit(&ray).is_none());
    }

    // Test a translated rectangle
    #[test]
    fn test_translated_rectangle() {
        let rectangle = Rectangle::new(
            Mat4::from_translation(Vec3::new(0.0, 5.0, 0.0)),
            test_material(),
        );

        let ray = Ray::new(Vec3::ZERO, Vec3::Y);

        let hit = rectangle.hit(&ray).unwrap();

        assert!((hit.t - 5.0).abs() < 1e-5);

        assert!((hit.point - Vec3::new(0.0, 5.0, 0.0)).length() < 1e-5);
    }

    // Test a scaled rectangle
    #[test]
    fn test_scaled_rectangle() {
        let rectangle = Rectangle::new(Mat4::from_scale(Vec3::new(7.0, 1.0, 3.0)), test_material());

        let ray = Ray::new(Vec3::new(3.0, 2.0, 1.0), Vec3::NEG_Y);

        let hit = rectangle.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);

        assert!((hit.point - Vec3::new(3.0, 0.0, 1.0)).length() < 1e-5);
    }

    // Test texture coordinates
    #[test]
    fn test_rectangle_uv() {
        let rectangle = Rectangle::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.25, 2.0, -0.25), Vec3::NEG_Y);

        let hit = rectangle.hit(&ray).unwrap();

        assert!((hit.uv - Vec2::new(0.75, 0.25)).length() < 1e-5);
    }

    // Test a shadow ray ending before the rectangle
    #[test]
    fn test_rectangle_shadow_endpoint() {
        let rectangle = Rectangle::new(
            Mat4::from_translation(Vec3::new(0.0, 5.0, 0.0)),
            test_material(),
        );

        let ray = Ray::new(Vec3::ZERO, Vec3::Y);

        assert!(!rectangle.shadow_hit(&ray, 0.001, 4.999,));

        assert!(rectangle.shadow_hit(&ray, 0.001, 6.0,));
    }
}
