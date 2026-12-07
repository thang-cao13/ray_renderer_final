use glam::Vec3;

use crate::light::{AreaLight, PointLight};
use crate::ray::Ray;
use crate::shape::{Hit, Shape};

// ----------------------------------------------------
// Scene structure
// ----------------------------------------------------

pub struct Scene {
    // All shapes in the scene
    pub shapes: Vec<Box<dyn Shape>>,

    // Point lights
    pub lights: Vec<PointLight>,

    // Rectangular area lights
    pub area_lights: Vec<AreaLight>,

    // Background color
    pub background: Vec3,

    // Ambient lighting
    pub ambient: Vec3,
}

impl Scene {
    // Constructor
    pub fn new(background: Vec3, ambient: Vec3) -> Scene {
        Scene {
            shapes: Vec::new(),
            lights: Vec::new(),
            area_lights: Vec::new(),
            background,
            ambient,
        }
    }

    // Add a shape to the scene
    pub fn add_shape<S: Shape + 'static>(&mut self, shape: S) {
        self.shapes.push(Box::new(shape));
    }

    // Add a point light
    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    // Add a rectangular area light
    pub fn add_area_light(&mut self, light: AreaLight) {
        self.area_lights.push(light);
    }

    // Find the closest intersection in the scene
    pub fn hit(&self, ray: &Ray) -> Option<Hit> {
        let mut closest_hit: Option<Hit> = None;
        let mut closest_t = f32::INFINITY;

        for (index, shape) in self.shapes.iter().enumerate() {
            if let Some(mut hit) = shape.hit(ray) {
                if hit.t > 0.001 && hit.t < closest_t {
                    closest_t = hit.t;

                    hit.shape_index = Some(index);

                    closest_hit = Some(hit);
                }
            }
        }

        closest_hit
    }

    // Check whether any shape blocks a shadow ray
    pub fn any_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        for shape in &self.shapes {
            if shape.shadow_hit(ray, t_min, t_max) {
                return true;
            }
        }

        false
    }
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    use glam::Mat4;

    use crate::material::Material;
    use crate::sphere::Sphere;

    fn test_material() -> Material {
        Material::new(Vec3::ONE, Vec3::ZERO, 1.0)
    }

    // Test creating an empty scene
    #[test]
    fn test_scene_new() {
        let scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        assert!(scene.shapes.is_empty());
        assert!(scene.lights.is_empty());
        assert!(scene.area_lights.is_empty());
        assert_eq!(scene.ambient, Vec3::splat(0.1));
    }

    // Test adding a shape
    #[test]
    fn test_add_shape() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_shape(Sphere::new(Mat4::IDENTITY, test_material()));

        assert_eq!(scene.shapes.len(), 1);
    }

    // Test adding a point light
    #[test]
    fn test_add_light() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::Y, Vec3::ONE));

        assert_eq!(scene.lights.len(), 1);
    }

    // Test adding an area light
    #[test]
    fn test_add_area_light() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_area_light(AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::X,
            Vec3::Z,
            Vec3::ONE,
            4,
        ));

        assert_eq!(scene.area_lights.len(), 1);
        assert_eq!(scene.area_lights[0].sample_count(), 16);
    }

    // Test finding the nearest shape
    #[test]
    fn test_nearest_hit() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_shape(Sphere::new(Mat4::IDENTITY, test_material()));

        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 0.0, -4.0)),
            test_material(),
        ));

        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::NEG_Z);

        let hit = scene.hit(&ray).unwrap();

        assert!((hit.t - 4.0).abs() < 1e-5);
        assert_eq!(hit.shape_index, Some(0));
    }

    // Test a ray missing the scene
    #[test]
    fn test_scene_miss() {
        let scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        let ray = Ray::new(Vec3::ZERO, Vec3::Z);

        assert!(scene.hit(&ray).is_none());
    }

    // Test shadow visibility
    #[test]
    fn test_any_hit() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_shape(Sphere::new(Mat4::IDENTITY, test_material()));

        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::NEG_Z);

        assert!(scene.any_hit(&ray, 0.001, 10.0));
        assert!(!scene.any_hit(&ray, 0.001, 2.0));
    }
}
