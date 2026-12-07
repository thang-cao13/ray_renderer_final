use glam::Vec3;

use crate::light::PointLight;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};

// Scene stores all objects and lights
pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    pub background: Vec3,
    pub ambient: Vec3,
}

impl Scene {
    // Constructor
    pub fn new(background: Vec3, ambient: Vec3) -> Scene {
        Scene {
            shapes: Vec::new(),
            lights: Vec::new(),
            background,
            ambient,
        }
    }

    // Add a shape to the scene
    pub fn add_shape<T>(&mut self, shape: T)
    where
        T: Shape + 'static,
    {
        self.shapes.push(Box::new(shape));
    }

    // Add a point light
    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    // Find the closest intersection
    pub fn hit(&self, ray: &Ray) -> Option<Hit> {
        let mut closest_t = f32::INFINITY;
        let mut closest_hit: Option<Hit> = None;

        // Test every shape in the scene
        for (shape_index, shape) in self.shapes.iter().enumerate() {
            if let Some(mut hit) = shape.hit(ray) {
                // Keep only the nearest positive hit
                if hit.t > 0.001 && hit.t < closest_t {
                    closest_t = hit.t;

                    // Record which shape was hit
                    hit.shape_index = Some(shape_index);

                    closest_hit = Some(hit);
                }
            }
        }

        closest_hit
    }

    // Check whether any shape blocks a ray
    pub fn any_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        if t_max <= t_min {
            return false;
        }

        // Check all shapes
        for shape in &self.shapes {
            if shape.shadow_hit(ray, t_min, t_max) {
                return true;
            }
        }

        false
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    use glam::Mat4;

    use crate::material::Material;
    use crate::plane::Plane;
    use crate::sphere::Sphere;

    fn test_material() -> Material {
        Material::new(Vec3::new(0.8, 0.3, 0.2), Vec3::ONE, 32.0)
    }

    // Test creating a scene
    #[test]
    fn test_scene_new() {
        let scene = Scene::new(Vec3::new(0.1, 0.2, 0.3), Vec3::splat(0.1));

        assert!(scene.shapes.is_empty());
        assert!(scene.lights.is_empty());
        assert_eq!(scene.background, Vec3::new(0.1, 0.2, 0.3));
        assert_eq!(scene.ambient, Vec3::splat(0.1));
    }

    // Test adding a shape
    #[test]
    fn test_add_shape() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        scene.add_shape(Sphere::new(Mat4::IDENTITY, test_material()));

        assert_eq!(scene.shapes.len(), 1);
    }

    // Test adding a light
    #[test]
    fn test_add_light() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        scene.add_light(PointLight::new(Vec3::new(2.0, 5.0, 3.0), Vec3::ONE));

        assert_eq!(scene.lights.len(), 1);
    }

    // Test closest sphere intersection
    #[test]
    fn test_scene_closest_hit() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        // Far sphere
        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 0.0, -8.0)),
            test_material(),
        ));

        // Near sphere
        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 0.0, -4.0)),
            test_material(),
        ));

        let ray = Ray::new(Vec3::ZERO, Vec3::NEG_Z);

        let hit = scene.hit(&ray).unwrap();

        // Near sphere is shape 1
        assert_eq!(hit.shape_index, Some(1));
        assert!((hit.t - 3.0).abs() < 1e-5);
    }

    // Test that a sphere blocks a shadow ray
    #[test]
    fn test_scene_any_hit() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0)),
            test_material(),
        ));

        let ray = Ray::new(Vec3::ZERO, Vec3::NEG_Z);

        assert!(scene.any_hit(&ray, 0.001, 10.0));
    }

    // Test that an object beyond the light
    // does not block the shadow ray
    #[test]
    fn test_scene_shadow_distance() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0)),
            test_material(),
        ));

        let ray = Ray::new(Vec3::ZERO, Vec3::NEG_Z);

        assert!(!scene.any_hit(&ray, 0.001, 3.0));
    }

    // Test different shape types together
    #[test]
    fn test_multiple_shape_types() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0)),
            test_material(),
        ));

        scene.add_shape(Plane::new(Mat4::IDENTITY, test_material()));

        assert_eq!(scene.shapes.len(), 2);
    }
}
