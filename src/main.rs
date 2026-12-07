mod camera;
mod film;
mod light;
mod material;
mod plane;
mod ray;
mod render;
mod scene;
mod shading;
mod shape;
mod sphere;
mod texture;

use std::sync::Arc;

use glam::{Mat4, Vec3};

use camera::Camera;
use film::Film;
use light::PointLight;
use material::Material;
use render::render;
use scene::Scene;
use sphere::Sphere;
use texture::Texture;

// ----------------------------------------------------
// Generate deterministic pseudo-random numbers
// ----------------------------------------------------

fn random_float(seed: &mut u32) -> f32 {
    // Linear congruential generator
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);

    (*seed as f64 / u32::MAX as f64) as f32
}

// ----------------------------------------------------
// Create a starfield using emissive spheres
// ----------------------------------------------------

fn add_starfield(scene: &mut Scene, count: usize) {
    let mut seed = 12345u32;

    for _ in 0..count {
        // Random positions behind Earth
        let x = (random_float(&mut seed) - 0.5) * 35.0;
        let y = (random_float(&mut seed) - 0.5) * 22.0;
        let z = -12.0 - random_float(&mut seed) * 10.0;

        // Mostly small stars, with a few larger ones
        let size_random = random_float(&mut seed);

        let radius = if size_random < 0.90 {
            0.014 + random_float(&mut seed) * 0.022
        } else {
            0.038 + random_float(&mut seed) * 0.025
        };

        // Brightness variation
        let brightness = 0.55 + random_float(&mut seed) * 0.45;

        // Slight warm and cool star colors
        let color_random = random_float(&mut seed);

        let star_color = if color_random < 0.15 {
            Vec3::new(1.0, 0.88, 0.72)
        } else if color_random < 0.30 {
            Vec3::new(0.75, 0.85, 1.0)
        } else {
            Vec3::ONE
        };

        // Purely emissive star material
        let star_material =
            Material::new(Vec3::ZERO, Vec3::ZERO, 1.0).with_emission(star_color * brightness);

        // Transform star into position
        let transform =
            Mat4::from_translation(Vec3::new(x, y, z)) * Mat4::from_scale(Vec3::splat(radius));

        scene.add_shape(Sphere::new(transform, star_material));
    }
}

// ----------------------------------------------------
// Main: Render Earth with texture mapping
// ----------------------------------------------------

fn main() {
    // ------------------------------------------------
    // Image resolution
    // ------------------------------------------------

    let width = 1600;
    let height = 900;

    let mut film = Film::new(width, height);

    // ------------------------------------------------
    // Create scene
    // ------------------------------------------------

    // Ambient lighting reveals some detail
    // in the darker regions of Earth
    let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.16));

    // ------------------------------------------------
    // Load Earth texture
    // ------------------------------------------------

    let earth_texture =
        Arc::new(Texture::load("assets/earth-map.jpg").expect("Failed to load Earth texture"));

    println!(
        "Loaded Earth texture: {} x {}",
        earth_texture.width(),
        earth_texture.height()
    );

    // ------------------------------------------------
    // Earth material
    // ------------------------------------------------

    // White diffuse preserves the texture colors
    let earth_material =
        Material::new(Vec3::ONE, Vec3::splat(0.10), 64.0).with_texture(earth_texture);

    // ------------------------------------------------
    // Create Earth sphere
    // ------------------------------------------------

    // Preserve the current continent orientation
    let earth_rotation = Mat4::from_rotation_y(0.35);

    // Earth radius = 2
    let earth_scale = Mat4::from_scale(Vec3::splat(2.0));

    scene.add_shape(Sphere::new(earth_rotation * earth_scale, earth_material));

    // ------------------------------------------------
    // Create starfield
    // ------------------------------------------------

    add_starfield(&mut scene, 350);

    println!("Created 350 background stars.");

    // ------------------------------------------------
    // Main point light
    // ------------------------------------------------

    // Warm light from the upper-left
    scene.add_light(PointLight::new(
        Vec3::new(-5.0, 6.0, 8.0),
        Vec3::new(1.0, 0.98, 0.94),
    ));

    // ------------------------------------------------
    // Camera
    // ------------------------------------------------

    let camera = Camera::new(
        Vec3::new(0.0, 0.3, 7.0),
        Vec3::ZERO,
        Vec3::Y,
        42.0,
        film.aspect(),
    );

    // ------------------------------------------------
    // Render scene
    // ------------------------------------------------

    println!("Rendering Earth texture scene...");

    render(&camera, &mut film, &scene);

    // ------------------------------------------------
    // Save final image
    // ------------------------------------------------

    film.save("earth_texture.png");

    println!("Saved earth_texture.png");
}
