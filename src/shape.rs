use glam::{Mat4, Vec2, Vec3};

use crate::material::Material;
use crate::ray::Ray;

// Common properties shared by all shapes
#[derive(Clone, Debug)]
pub struct BaseShape {
    pub transform: Mat4,
    pub material: Material,
}

impl BaseShape {
    // Constructor
    pub fn new(transform: Mat4, material: Material) -> BaseShape {
        BaseShape {
            transform,
            material,
        }
    }
}

// Information returned by a successful intersection
#[derive(Clone, Debug)]
pub struct Hit {
    // Distance along the ray
    pub t: f32,

    // Intersection point in world coordinates
    pub point: Vec3,

    // Surface normal in world coordinates
    pub normal: Vec3,

    // Material of the intersected shape
    pub material: Material,

    // Index of the shape in the scene
    pub shape_index: Option<usize>,

    // Texture coordinates (u, v)
    pub uv: Vec2,
}

// Common interface for all shapes
pub trait Shape {
    // Return the closest intersection with this shape
    fn hit(&self, ray: &Ray) -> Option<Hit>;

    // Check whether the shape blocks a shadow ray
    fn shadow_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        if let Some(hit) = self.hit(ray) {
            hit.t >= t_min && hit.t <= t_max
        } else {
            false
        }
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    // Test creating a BaseShape
    #[test]
    fn test_base_shape_new() {
        let transform = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));

        let material = Material::new(Vec3::new(0.8, 0.4, 0.2), Vec3::ONE, 32.0);

        let base = BaseShape::new(transform, material);

        assert_eq!(base.transform, transform);
        assert_eq!(base.material.diffuse, Vec3::new(0.8, 0.4, 0.2));
        assert_eq!(base.material.specular, Vec3::ONE);
        assert_eq!(base.material.shininess, 32.0);
    }

    // Test storing intersection information
    #[test]
    fn test_hit_data() {
        let material = Material::new(Vec3::new(0.5, 0.6, 0.7), Vec3::ONE, 64.0);

        let hit = Hit {
            t: 5.0,
            point: Vec3::new(1.0, 2.0, 3.0),
            normal: Vec3::Y,
            material,
            shape_index: Some(0),
            uv: Vec2::new(0.25, 0.75),
        };

        assert_eq!(hit.t, 5.0);
        assert_eq!(hit.point, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(hit.normal, Vec3::Y);
        assert_eq!(hit.shape_index, Some(0));
        assert_eq!(hit.uv, Vec2::new(0.25, 0.75));
    }

    // Test that Shape supports different implementations
    struct TestShape;

    impl Shape for TestShape {
        fn hit(&self, ray: &Ray) -> Option<Hit> {
            let t = 2.0;

            Some(Hit {
                t,
                point: ray.at(t),
                normal: Vec3::Y,
                material: Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
                shape_index: None,
                uv: Vec2::ZERO,
            })
        }
    }

    // Test polymorphism through the Shape trait
    #[test]
    fn test_shape_trait() {
        let shape: Box<dyn Shape> = Box::new(TestShape);

        let ray = Ray::new(Vec3::ZERO, Vec3::NEG_Z);

        let hit = shape.hit(&ray).unwrap();

        assert_eq!(hit.t, 2.0);
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -2.0));
    }

    // Test shadow intersection within distance
    #[test]
    fn test_shadow_hit() {
        let shape = TestShape;

        let ray = Ray::new(Vec3::ZERO, Vec3::NEG_Z);

        assert!(shape.shadow_hit(&ray, 0.001, 5.0));

        assert!(!shape.shadow_hit(&ray, 0.001, 1.0));
    }
}
