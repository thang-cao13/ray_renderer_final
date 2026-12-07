use glam::Vec3;

use rand::Rng;

use crate::ray::Ray;
use crate::sampling::{jittered_sample, sample_glossy_direction};
use crate::scene::Scene;
use crate::shape::Hit;

// Small offset to prevent self-intersections
const EPSILON: f32 = 0.001;

// Maximum number of reflection bounces
const MAX_REFLECTION_DEPTH: u32 = 2;

// ----------------------------------------------------
// Calculate lighting from one sampled light position
// ----------------------------------------------------

fn shade_light_sample(
    hit: &Hit,
    scene: &Scene,
    diffuse_color: Vec3,
    normal: Vec3,
    view_direction: Vec3,
    light_position: Vec3,
    light_intensity: Vec3,
) -> Vec3 {
    // Vector from the surface to the light
    let to_light = light_position - hit.point;

    // Distance to the light
    let light_distance = to_light.length();

    if light_distance <= EPSILON {
        return Vec3::ZERO;
    }

    // Normalized direction toward the light
    let light_direction = to_light / light_distance;

    // ------------------------------------------------
    // Lambert diffuse shading
    // ------------------------------------------------

    let n_dot_l = normal.dot(light_direction).max(0.0);

    // Light is behind the surface
    if n_dot_l <= 0.0 {
        return Vec3::ZERO;
    }

    // ------------------------------------------------
    // Shadow visibility test
    // ------------------------------------------------

    // Offset the ray to prevent shadow acne
    let shadow_origin = hit.point + normal * EPSILON;

    // Calculate the direction and distance from
    // the offset origin to the sampled light position.
    let shadow_to_light = light_position - shadow_origin;

    let shadow_distance = shadow_to_light.length();

    if shadow_distance <= EPSILON {
        return Vec3::ZERO;
    }

    let shadow_ray = Ray::new(shadow_origin, shadow_to_light / shadow_distance);

    // Only objects between the surface and
    // the light can block this sample.
    let in_shadow = scene.any_hit(&shadow_ray, EPSILON, shadow_distance - EPSILON);

    // A blocked light sample contributes no
    // diffuse or specular illumination.
    if in_shadow {
        return Vec3::ZERO;
    }

    // ------------------------------------------------
    // Lambert diffuse contribution
    // ------------------------------------------------

    let diffuse = diffuse_color * light_intensity * n_dot_l;

    // ------------------------------------------------
    // Blinn-Phong specular contribution
    // ------------------------------------------------

    let half_vector = view_direction + light_direction;

    let mut specular = Vec3::ZERO;

    if half_vector.length_squared() > 1e-12 {
        let half_direction = half_vector.normalize();

        let n_dot_h = normal.dot(half_direction).max(0.0);

        let specular_amount = n_dot_h.powf(hit.material.shininess.max(0.0));

        specular = hit.material.specular * light_intensity * specular_amount;
    }

    diffuse + specular
}

// ----------------------------------------------------
// Calculate local surface illumination
// ----------------------------------------------------

fn shade_local<R: Rng + ?Sized>(hit: &Hit, ray: &Ray, scene: &Scene, rng: &mut R) -> Vec3 {
    // ------------------------------------------------
    // Texture lookup
    // ------------------------------------------------

    let diffuse_color = hit.material.diffuse_at(hit.uv);

    // ------------------------------------------------
    // Ambient and emissive lighting
    // ------------------------------------------------

    let mut color = hit.material.emission + diffuse_color * scene.ambient;

    // Purely emissive or non-light-reactive material
    if diffuse_color == Vec3::ZERO && hit.material.specular == Vec3::ZERO {
        return color;
    }

    let normal = hit.normal.normalize_or_zero();

    let view_direction = -ray.direction().normalize_or_zero();

    // ------------------------------------------------
    // Point lights: hard shadows
    // ------------------------------------------------

    for light in &scene.lights {
        color += shade_light_sample(
            hit,
            scene,
            diffuse_color,
            normal,
            view_direction,
            light.position,
            light.intensity,
        );
    }

    // ------------------------------------------------
    // Rectangular area lights: soft shadows
    // ------------------------------------------------

    for light in &scene.area_lights {
        let n = light.samples_per_axis;

        let mut accumulated_light = Vec3::ZERO;

        // Divide the rectangular light into
        // n x n sampling regions.
        for sample_y in 0..n {
            for sample_x in 0..n {
                // Random position inside one region
                let uv = jittered_sample(sample_x, sample_y, n, rng);

                // Convert UV into a 3D light position
                let light_position = light.sample_position(uv);

                // Evaluate the light contribution
                // and visibility for this sample.
                accumulated_light += shade_light_sample(
                    hit,
                    scene,
                    diffuse_color,
                    normal,
                    view_direction,
                    light_position,
                    light.intensity,
                );
            }
        }

        // Average all light samples, including
        // samples blocked by other objects.
        color += accumulated_light / light.sample_count() as f32;
    }

    color
}

// ----------------------------------------------------
// Recursive shading with glossy reflection
// ----------------------------------------------------

fn shade_recursive<R: Rng + ?Sized>(
    hit: &Hit,
    ray: &Ray,
    scene: &Scene,
    rng: &mut R,
    depth: u32,
) -> Vec3 {
    // Calculate ordinary local illumination
    let local_color = shade_local(hit, ray, scene, rng);

    let reflectivity = hit.material.reflectivity;

    // Stop recursion if the material is not
    // reflective or the depth limit is reached.
    if reflectivity <= 0.0 || depth == 0 {
        return local_color;
    }

    // ------------------------------------------------
    // Ideal mirror reflection
    // ------------------------------------------------

    let normal = hit.normal.normalize_or_zero();

    let incoming = ray.direction().normalize_or_zero();

    // Reflection equation:
    // r = d - 2(d dot n)n
    let reflection = (incoming - 2.0 * incoming.dot(normal) * normal).normalize();

    // ------------------------------------------------
    // Glossy reflection sampling
    // ------------------------------------------------

    let reflected_direction =
        sample_glossy_direction(reflection, normal, hit.material.roughness, rng);

    // Offset the reflected ray origin to prevent
    // intersecting the same surface immediately.
    let reflected_origin = hit.point + normal * EPSILON;

    let reflected_ray = Ray::new(reflected_origin, reflected_direction);

    // ------------------------------------------------
    // Trace the reflected ray
    // ------------------------------------------------

    let reflected_color = if let Some(reflected_hit) = scene.hit(&reflected_ray) {
        // Recursively shade the reflected object
        shade_recursive(&reflected_hit, &reflected_ray, scene, rng, depth - 1)
    } else {
        // Reflection ray sees the background
        scene.background
    };

    // ------------------------------------------------
    // Combine local and reflected colors
    // ------------------------------------------------

    local_color * (1.0 - reflectivity) + reflected_color * reflectivity
}

// ----------------------------------------------------
// Public shading interface
// ----------------------------------------------------

pub fn shade_pixel<R: Rng + ?Sized>(hit: &Hit, ray: &Ray, scene: &Scene, rng: &mut R) -> Vec3 {
    let color = shade_recursive(hit, ray, scene, rng, MAX_REFLECTION_DEPTH);

    color.clamp(Vec3::ZERO, Vec3::ONE)
}

// ----------------------------------------------------
// Unit tests
// ----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    use glam::{Mat4, Vec2};

    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use crate::light::{AreaLight, PointLight};
    use crate::material::Material;
    use crate::sphere::Sphere;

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
        let mut rng = StdRng::seed_from_u64(42);

        let scene = Scene::new(Vec3::ZERO, Vec3::splat(0.2));

        let hit = test_hit(Vec3::new(0.8, 0.4, 0.2), Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - Vec3::new(0.16, 0.08, 0.04)).length() < 1e-5);
    }

    // Test Lambert diffuse shading
    #[test]
    fn test_lambert_diffuse() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::new(0.8, 0.4, 0.2), Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - Vec3::new(0.8, 0.4, 0.2)).length() < 1e-5);
    }

    // Test light behind the surface
    #[test]
    fn test_light_behind_surface() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::new(0.0, -5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::ONE, Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert_eq!(color, Vec3::ZERO);
    }

    // Test Blinn-Phong specular highlight
    #[test]
    fn test_specular_highlight() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_light(PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::ZERO, Vec3::ONE, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - Vec3::ONE).length() < 1e-5);
    }

    // Test hard shadows
    #[test]
    fn test_hard_shadow() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.1));

        // Sphere blocking the light
        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 2.5, 0.0)) * Mat4::from_scale(Vec3::splat(0.5)),
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        scene.add_light(PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE));

        let hit = test_hit(Vec3::new(0.8, 0.4, 0.2), Vec3::ZERO, 32.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - Vec3::new(0.08, 0.04, 0.02)).length() < 1e-5);
    }

    // Test emissive materials
    #[test]
    fn test_emissive_material() {
        let mut rng = StdRng::seed_from_u64(42);

        let scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        let mut hit = test_hit(Vec3::ZERO, Vec3::ZERO, 1.0);

        hit.material.emission = Vec3::new(1.0, 0.8, 0.6);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert_eq!(color, Vec3::new(1.0, 0.8, 0.6));
    }

    // Test an unobstructed area light
    #[test]
    fn test_area_light_visible() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_area_light(AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 4.0),
            Vec3::ONE,
            8,
        ));

        let hit = test_hit(Vec3::ONE, Vec3::ZERO, 1.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!(color.x > 0.8);
        assert!(color.x <= 1.0);
    }

    // Test partial visibility of an area light
    #[test]
    fn test_soft_shadow() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        scene.add_area_light(AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 4.0),
            Vec3::ONE,
            8,
        ));

        let hit = test_hit(Vec3::ONE, Vec3::ZERO, 1.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        // Calculate fully visible lighting
        let visible_color = shade_pixel(&hit, &ray, &scene, &mut rng);

        // Add a sphere that blocks only part
        // of the rectangular light.
        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 2.5, 0.0)) * Mat4::from_scale(Vec3::splat(0.6)),
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        // Reset the seed for a fair comparison
        let mut rng = StdRng::seed_from_u64(42);

        let shadow_color = shade_pixel(&hit, &ray, &scene, &mut rng);

        // Partial visibility should produce
        // a color between black and fully lit.
        assert!(shadow_color.x > 0.0);
        assert!(shadow_color.x < visible_color.x);
    }

    // Test that light intensity is averaged
    // rather than multiplied by sample count.
    #[test]
    fn test_area_light_average() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);

        // A zero-size area light behaves
        // like a point light.
        scene.add_area_light(AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::splat(0.5),
            8,
        ));

        let hit = test_hit(Vec3::ONE, Vec3::ZERO, 1.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - Vec3::splat(0.5)).length() < 1e-5);
    }

    // Test that a perfect mirror reflects
    // the background color.
    #[test]
    fn test_mirror_background() {
        let mut rng = StdRng::seed_from_u64(42);

        let background = Vec3::new(0.2, 0.4, 0.6);

        let scene = Scene::new(background, Vec3::ZERO);

        let mut hit = test_hit(Vec3::ZERO, Vec3::ZERO, 1.0);

        hit.material = hit.material.with_reflection(1.0, 0.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - background).length() < 1e-5);
    }

    // Test that local and reflected colors
    // are blended using reflectivity.
    #[test]
    fn test_reflection_blending() {
        let mut rng = StdRng::seed_from_u64(42);

        let scene = Scene::new(Vec3::new(0.0, 0.0, 1.0), Vec3::ONE);

        let mut hit = test_hit(Vec3::new(1.0, 0.0, 0.0), Vec3::ZERO, 1.0);

        hit.material = hit.material.with_reflection(0.5, 0.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        let expected = Vec3::new(0.5, 0.0, 0.5);

        assert!((color - expected).length() < 1e-5);
    }

    // Test that reflection recursion stops
    // when the depth limit is reached.
    #[test]
    fn test_reflection_depth_limit() {
        let mut rng = StdRng::seed_from_u64(42);

        let scene = Scene::new(Vec3::ONE, Vec3::ZERO);

        let mut hit = test_hit(Vec3::ZERO, Vec3::ZERO, 1.0);

        hit.material = hit.material.with_reflection(1.0, 0.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_recursive(&hit, &ray, &scene, &mut rng, 0);

        assert_eq!(color, Vec3::ZERO);
    }

    // Test reflection of another object
    #[test]
    fn test_reflected_object() {
        let mut rng = StdRng::seed_from_u64(42);

        let mut scene = Scene::new(Vec3::ZERO, Vec3::ONE);

        // Red sphere above the reflective surface
        scene.add_shape(Sphere::new(
            Mat4::from_translation(Vec3::new(0.0, 3.0, 0.0)),
            Material::new(Vec3::X, Vec3::ZERO, 1.0),
        ));

        let mut hit = test_hit(Vec3::ZERO, Vec3::ZERO, 1.0);

        hit.material = hit.material.with_reflection(1.0, 0.0);

        let ray = Ray::new(Vec3::Y, Vec3::NEG_Y);

        let color = shade_pixel(&hit, &ray, &scene, &mut rng);

        assert!((color - Vec3::X).length() < 1e-5);
    }
}
