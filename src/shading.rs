use glam::{Vec2, Vec3};

use crate::ray::Ray;
use crate::scene::Scene;
use crate::shape::Hit;

// Small offset to prevent self-intersections
const EPSILON: f32 = 0.001;

// Calculate pixel color using Lambert diffuse,
// Blinn-Phong specular, emission, and hard shadows.
pub fn shade_pixel(hit: &Hit, ray: &Ray, scene: &Scene) -> Vec3 {
    // ----------------------------------------
    // Texture lookup
    // ----------------------------------------

    // Use the texture color if one exists
    let diffuse_color = hit.material.diffuse_at(hit.uv);

    // ----------------------------------------
    // Emissive lighting
    // ----------------------------------------

    let emission = hit.material.emission;

    // Purely emissive objects do not need
    // diffuse or specular lighting
    if diffuse_color == Vec3::ZERO && hit.material.specular == Vec3::ZERO {
        return emission.clamp(Vec3::ZERO, Vec3::ONE);
    }

    // ----------------------------------------
    // Ambient lighting
    // ----------------------------------------

    let mut color = emission + diffuse_color * scene.ambient;

    // Normalize the surface normal
    let normal = hit.normal.normalize_or_zero();

    // Direction toward the camera
    let view_direction = -ray.direction().normalize_or_zero();

    // ----------------------------------------
    // Process each point light
    // ----------------------------------------

    for light in &scene.lights {
        // Vector from the hit point to the light
        let to_light = light.position - hit.point;

        // Distance to the light
        let light_distance = to_light.length();

        // Avoid division by zero
        if light_distance <= EPSILON {
            continue;
        }

        // Normalized direction toward light
        let light_direction = to_light / light_distance;

        // ----------------------------------------
        // Lambert diffuse shading
        // ----------------------------------------

        let n_dot_l = normal.dot(light_direction).max(0.0);

        if n_dot_l <= 0.0 {
            continue;
        }

        // ----------------------------------------
        // Hard shadows
        // ----------------------------------------

        let shadow_origin = hit.point + normal * EPSILON;

        let shadow_ray = Ray::new(shadow_origin, light_direction);

        let shadow_max = light_distance - EPSILON;

        let in_shadow = scene.any_hit(&shadow_ray, EPSILON, shadow_max);

        if in_shadow {
            continue;
        }

        // ----------------------------------------
        // Lambert diffuse contribution
        // ----------------------------------------

        let diffuse = diffuse_color * light.intensity * n_dot_l;

        // ----------------------------------------
        // Blinn-Phong specular contribution
        // ----------------------------------------

        let half_vector = view_direction + light_direction;

        let mut specular = Vec3::ZERO;

        if half_vector.length_squared() > 1e-12 {
            let half_direction = half_vector.normalize();

            let n_dot_h = normal.dot(half_direction).max(0.0);

            let specular_amount = n_dot_h.powf(hit.material.shininess.max(0.0));

            specular = hit.material.specular * light.intensity * specular_amount;
        }

        color += diffuse + specular;
    }

    // ----------------------------------------
    // Final RGB color
    // ----------------------------------------

    color.clamp(Vec3::ZERO, Vec3::ONE)
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    use crate::light::PointLight;
    use crate::material::Material;

    // Create a test intersection
    fn test_hit(diffuse: Vec3, specular: Vec3, shininess: f32) -> Hit {
        Hit {
            t: 1.0,
            point: Vec3::ZERO,
            normal: Vec3::Y,
            material: Material::new(diffuse, specular, shininess),
            shape_index: None,
            uv: Vec2::ZERO,
        }
    }

    // Test ambient lighting
    #[test]
    fn test_ambient_lighting() {
        let scene = Scene::new(Vec3::ZERO, Vec3::splat(0.2));

        let hit = test_hit(Vec3::new(0.8, 0.4, 0.2), Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene);

        assert!((color - Vec3::new(0.16, 0.08, 0.04)).length() < 1e-5);
    }

    // Test Lambert diffuse shading
    #[test]
    fn test_lambert_diffuse() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::new(0.8, 0.4, 0.2), Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene);

        assert!((color - Vec3::new(0.8, 0.4, 0.2)).length() < 1e-5);
    }

    // Test light behind the surface
    #[test]
    fn test_light_behind_surface() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::new(0.0, -5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::ONE, Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        assert_eq!(shade_pixel(&hit, &ray, &scene), Vec3::ZERO);
    }

    // Test Blinn-Phong specular highlight
    #[test]
    fn test_specular_highlight() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::ZERO, Vec3::ONE, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene);

        assert!((color - Vec3::ONE).length() < 1e-5);
    }

    // Test hard shadows
    #[test]
    fn test_hard_shadow() {
        use crate::sphere::Sphere;
        use glam::Mat4;

        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        // Sphere blocking the light
        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 2.5, 0.0)) * Mat4::from_scale(Vec3::splat(0.5)),
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        scene.add_light(PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::new(0.8, 0.4, 0.2), Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene);

        assert!((color - Vec3::new(0.08, 0.04, 0.02)).length() < 1e-5);
    }

    // Test that emissive objects remain bright
    // without ambient lighting or point lights
    #[test]
    fn test_emissive_material() {
        let scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        let mut hit = test_hit(Vec3::ZERO, Vec3::ZERO, 1.0);

        hit.material.emission = Vec3::new(1.0, 0.8, 0.6);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene);

        assert_eq!(color, Vec3::new(1.0, 0.8, 0.6));
    }
}
