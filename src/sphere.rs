use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{BaseShape, Hit, Shape};

// Sphere represented as a transformed unit sphere
pub struct Sphere {
    pub base: BaseShape,
}

// Convert a point on the unit sphere to UV coordinates
// Uses spherical projection from Lecture 14
pub fn spherical_uv(n: Vec3) -> Vec2 {
    // Longitude around the Y axis
    let phi = (-n.z).atan2(n.x).rem_euclid(TAU);

    // Latitude measured from the north pole
    let theta = n.y.clamp(-1.0, 1.0).acos();

    // Normalize both angles to [0, 1]
    Vec2::new(phi / TAU, theta / PI)
}

impl Sphere {
    // Constructor
    pub fn new(transform: Mat4, material: Material) -> Sphere {
        Sphere {
            base: BaseShape::new(transform, material),
        }
    }
}

// Implement the Shape trait for Sphere
impl Shape for Sphere {
    // Find the closest intersection with the sphere
    fn hit(&self, ray: &Ray) -> Option<Hit> {
        // Transform the ray into local coordinates
        let inverse = self.base.transform.inverse();
        let local_ray = ray.transform(inverse);

        // Unit sphere centered at the origin
        let origin = local_ray.origin();
        let direction = local_ray.direction();

        // Solve the quadratic equation
        let a = direction.dot(direction);

        if a <= 1e-12 {
            return None;
        }

        let half_b = origin.dot(direction);
        let c = origin.dot(origin) - 1.0;

        let discriminant = half_b * half_b - a * c;

        // No real intersection
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_discriminant = discriminant.sqrt();

        // Find the nearest positive intersection
        let mut t = (-half_b - sqrt_discriminant) / a;

        if t <= 0.001 {
            t = (-half_b + sqrt_discriminant) / a;

            if t <= 0.001 {
                return None;
            }
        }

        // Intersection point in local coordinates
        let local_point = local_ray.at(t);

        // Normal of the unit sphere
        let local_normal = local_point.normalize();

        // Calculate UV coordinates in local space
        let uv = spherical_uv(local_normal);

        // Transform the hit point into world coordinates
        let world_point = self.base.transform.transform_point3(local_point);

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
            uv,
        })
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    fn test_material() -> Material {
        Material::new(Vec3::new(0.8, 0.3, 0.2), Vec3::ONE, 32.0)
    }

    // Test creating a sphere
    #[test]
    fn test_sphere_new() {
        let sphere = Sphere::new(Mat4::IDENTITY, test_material());

        assert_eq!(sphere.base.transform, Mat4::IDENTITY);
        assert_eq!(sphere.base.material.diffuse, Vec3::new(0.8, 0.3, 0.2));
    }

    // Test a ray hitting the sphere
    #[test]
    fn test_sphere_hit() {
        let sphere = Sphere::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(0.0, 0.0, 3.0), Vec3::NEG_Z);

        let hit = sphere.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);
        assert!((hit.point - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-5);
        assert!((hit.normal - Vec3::Z).length() < 1e-5);

        // Positive Z corresponds to u = 0.75
        assert!((hit.uv.x - 0.75).abs() < 1e-5);
        assert!((hit.uv.y - 0.5).abs() < 1e-5);
    }

    // Test a ray missing the sphere
    #[test]
    fn test_sphere_miss() {
        let sphere = Sphere::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(3.0, 0.0, 0.0), Vec3::Y);

        assert!(sphere.hit(&ray).is_none());
    }

    // Test a translated sphere
    #[test]
    fn test_translated_sphere() {
        let sphere = Sphere::new(
            Mat4::from_translation(Vec3::new(2.0, 0.0, 0.0)),
            test_material(),
        );

        let ray = Ray::new(Vec3::new(2.0, 0.0, 3.0), Vec3::NEG_Z);

        let hit = sphere.hit(&ray).unwrap();

        assert!((hit.t - 2.0).abs() < 1e-5);
        assert!((hit.point - Vec3::new(2.0, 0.0, 1.0)).length() < 1e-5);

        assert!((hit.uv.x - 0.75).abs() < 1e-5);
    }

    // Test a scaled sphere
    #[test]
    fn test_scaled_sphere() {
        let sphere = Sphere::new(Mat4::from_scale(Vec3::splat(2.0)), test_material());

        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::NEG_Z);

        let hit = sphere.hit(&ray).unwrap();

        assert!((hit.t - 3.0).abs() < 1e-5);
        assert!((hit.point - Vec3::new(0.0, 0.0, 2.0)).length() < 1e-5);

        assert!((hit.uv.x - 0.75).abs() < 1e-5);
    }

    // Test a ray starting inside the sphere
    #[test]
    fn test_ray_inside_sphere() {
        let sphere = Sphere::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::ZERO, Vec3::X);

        let hit = sphere.hit(&ray).unwrap();

        assert!((hit.t - 1.0).abs() < 1e-5);
        assert!((hit.point - Vec3::X).length() < 1e-5);

        // Normal faces the incoming ray
        assert!((hit.normal + Vec3::X).length() < 1e-5);

        assert!((hit.uv.x - 0.0).abs() < 1e-5);
        assert!((hit.uv.y - 0.5).abs() < 1e-5);
    }

    // Test a tangent ray
    #[test]
    fn test_tangent_ray() {
        let sphere = Sphere::new(Mat4::IDENTITY, test_material());

        let ray = Ray::new(Vec3::new(1.0, 0.0, 3.0), Vec3::NEG_Z);

        let hit = sphere.hit(&ray).unwrap();

        assert!((hit.t - 3.0).abs() < 1e-5);
        assert!((hit.point - Vec3::X).length() < 1e-5);
    }

    // Test north pole UV
    #[test]
    fn test_north_pole_uv() {
        let uv = spherical_uv(Vec3::Y);

        assert!((uv.y - 0.0).abs() < 1e-5);
    }

    // Test south pole UV
    #[test]
    fn test_south_pole_uv() {
        let uv = spherical_uv(Vec3::NEG_Y);

        assert!((uv.y - 1.0).abs() < 1e-5);
    }

    // Test equator UV
    #[test]
    fn test_equator_uv() {
        let uv = spherical_uv(Vec3::X);

        assert!((uv.x - 0.0).abs() < 1e-5);
        assert!((uv.y - 0.5).abs() < 1e-5);
    }

    // Test opposite side of the equator
    #[test]
    fn test_opposite_equator_uv() {
        let uv = spherical_uv(Vec3::NEG_X);

        assert!((uv.x - 0.5).abs() < 1e-5);
        assert!((uv.y - 0.5).abs() < 1e-5);
    }

    // Test UV values are within the valid range
    #[test]
    fn test_uv_range() {
        let points = [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::Z,
            Vec3::NEG_Z,
            Vec3::new(1.0, 1.0, 1.0).normalize(),
        ];

        for point in points {
            let uv = spherical_uv(point);

            assert!(uv.x >= 0.0 && uv.x <= 1.0);
            assert!(uv.y >= 0.0 && uv.y <= 1.0);
        }
    }
}
