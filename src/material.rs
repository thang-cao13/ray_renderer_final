use std::sync::Arc;

use glam::{Vec2, Vec3};

use crate::texture::Texture;

// Material properties for Blinn-Phong shading
#[derive(Clone, Debug)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,

    // Optional image texture
    pub texture: Option<Arc<Texture>>,

    // Light emitted directly by the material
    pub emission: Vec3,

    // Reflection strength between 0 and 1
    pub reflectivity: f32,

    // Reflection roughness between 0 and 1
    pub roughness: f32,
}

impl Material {
    // Constructor for a regular material
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Material {
        Material {
            diffuse,
            specular,
            shininess,
            texture: None,
            emission: Vec3::ZERO,

            // Reflection disabled by default
            reflectivity: 0.0,
            roughness: 0.0,
        }
    }

    // Attach an image texture
    pub fn with_texture(mut self, texture: Arc<Texture>) -> Material {
        self.texture = Some(texture);
        self
    }

    // Set the emission color
    pub fn with_emission(mut self, emission: Vec3) -> Material {
        self.emission = emission;
        self
    }

    // Configure reflection properties
    pub fn with_reflection(mut self, reflectivity: f32, roughness: f32) -> Material {
        assert!(reflectivity.is_finite());
        assert!(roughness.is_finite());

        self.reflectivity = reflectivity.clamp(0.0, 1.0);

        self.roughness = roughness.clamp(0.0, 1.0);

        self
    }

    // Calculate diffuse color at texture coordinates
    pub fn diffuse_at(&self, uv: Vec2) -> Vec3 {
        match &self.texture {
            Some(texture) => self.diffuse * texture.sample(uv),
            None => self.diffuse,
        }
    }
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Test creating a material
    #[test]
    fn test_material_new() {
        let diffuse = Vec3::new(0.8, 0.3, 0.2);
        let specular = Vec3::ONE;
        let shininess = 32.0;

        let material = Material::new(diffuse, specular, shininess);

        assert_eq!(material.diffuse, diffuse);
        assert_eq!(material.specular, specular);
        assert_eq!(material.shininess, shininess);
        assert!(material.texture.is_none());
        assert_eq!(material.emission, Vec3::ZERO);
        assert_eq!(material.reflectivity, 0.0);
        assert_eq!(material.roughness, 0.0);
    }

    // Test a matte material
    #[test]
    fn test_matte_material() {
        let material = Material::new(Vec3::new(0.2, 0.6, 0.8), Vec3::ZERO, 1.0);

        assert_eq!(material.diffuse, Vec3::new(0.2, 0.6, 0.8));

        assert_eq!(material.specular, Vec3::ZERO);
    }

    // Test a shiny material
    #[test]
    fn test_shiny_material() {
        let material = Material::new(Vec3::new(0.9, 0.9, 0.9), Vec3::ONE, 128.0);

        assert_eq!(material.specular, Vec3::ONE);
        assert_eq!(material.shininess, 128.0);
    }

    // Test cloning a material
    #[test]
    fn test_material_clone() {
        let original = Material::new(Vec3::new(0.5, 0.4, 0.3), Vec3::splat(0.5), 64.0)
            .with_reflection(0.4, 0.2);

        let copied = original.clone();

        assert_eq!(copied.diffuse, original.diffuse);
        assert_eq!(copied.specular, original.specular);
        assert_eq!(copied.shininess, original.shininess);
        assert_eq!(copied.emission, original.emission);
        assert_eq!(copied.reflectivity, original.reflectivity);
        assert_eq!(copied.roughness, original.roughness);
    }

    // Test diffuse color without texture
    #[test]
    fn test_diffuse_without_texture() {
        let material = Material::new(Vec3::new(0.8, 0.4, 0.2), Vec3::ONE, 32.0);

        let color = material.diffuse_at(Vec2::new(0.25, 0.75));

        assert_eq!(color, Vec3::new(0.8, 0.4, 0.2));
    }

    // Test emissive material
    #[test]
    fn test_emissive_material() {
        let emission = Vec3::new(1.0, 0.9, 0.8);

        let material = Material::new(Vec3::ZERO, Vec3::ZERO, 1.0).with_emission(emission);

        assert_eq!(material.emission, emission);
        assert_eq!(material.diffuse, Vec3::ZERO);
    }

    // Test reflection properties
    #[test]
    fn test_reflective_material() {
        let material = Material::new(Vec3::ONE, Vec3::ONE, 64.0).with_reflection(0.5, 0.15);

        assert_eq!(material.reflectivity, 0.5);
        assert_eq!(material.roughness, 0.15);
    }

    // Test mirror material
    #[test]
    fn test_mirror_material() {
        let material = Material::new(Vec3::ZERO, Vec3::ZERO, 1.0).with_reflection(1.0, 0.0);

        assert_eq!(material.reflectivity, 1.0);
        assert_eq!(material.roughness, 0.0);
    }

    // Test clamping reflection properties
    #[test]
    fn test_reflection_clamping() {
        let material = Material::new(Vec3::ONE, Vec3::ZERO, 1.0).with_reflection(2.0, -0.5);

        assert_eq!(material.reflectivity, 1.0);
        assert_eq!(material.roughness, 0.0);
    }
}
