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

use std::fs;
use std::time::Instant;

use glam::{Mat4, Vec3};

use camera::Camera;
use film::Film;
use light::PointLight;
use material::Material;
use plane::Plane;
use render::render;
use scene::Scene;
use sphere::Sphere;

// ----------------------------------------------------
// Create the five-sphere scene
// ----------------------------------------------------

fn create_scene() -> Scene {
    // Background color and ambient lighting
    let mut scene = Scene::new(Vec3::new(0.08, 0.10, 0.15), Vec3::splat(0.15));

    // ------------------------------------------------
    // Ground plane
    // ------------------------------------------------

    let ground_material = Material::new(Vec3::new(0.65, 0.65, 0.65), Vec3::splat(0.05), 16.0);

    scene.add_shape(Plane::new(Mat4::IDENTITY, ground_material));

    // ------------------------------------------------
    // Sphere properties
    // ------------------------------------------------

    let radius = 0.75;

    // Sphere positions at different distances
    // from the camera.
    let positions = [
        Vec3::new(-3.0, radius, 3.0),
        Vec3::new(-1.5, radius, 1.5),
        Vec3::new(0.0, radius, 0.0),
        Vec3::new(1.5, radius, -1.5),
        Vec3::new(3.0, radius, -3.0),
    ];

    // Diffuse colors for the five spheres
    let colors = [
        Vec3::new(0.85, 0.08, 0.08),
        Vec3::new(0.90, 0.55, 0.06),
        Vec3::new(0.08, 0.65, 0.25),
        Vec3::new(0.06, 0.25, 0.85),
        Vec3::new(0.55, 0.12, 0.75),
    ];

    // Different specular strengths
    let specular_strengths = [0.15, 0.25, 0.40, 0.55, 0.75];

    // Different Phong exponents
    let shininess_values = [16.0, 32.0, 64.0, 128.0, 250.0];

    // ------------------------------------------------
    // Create the five spheres
    // ------------------------------------------------

    for i in 0..5 {
        let material = Material::new(
            colors[i],
            Vec3::splat(specular_strengths[i]),
            shininess_values[i],
        );

        // Scale the unit sphere and translate it
        // to its position on the ground.
        let transform =
            Mat4::from_translation(positions[i]) * Mat4::from_scale(Vec3::splat(radius));

        scene.add_shape(Sphere::new(transform, material));
    }

    // ------------------------------------------------
    // Point light
    // ------------------------------------------------

    // The baseline uses a point light to produce
    // hard shadows. Later, we will replace this
    // with a rectangular area light.
    scene.add_light(PointLight::new(
        Vec3::new(-4.0, 7.0, 5.0),
        Vec3::new(1.0, 0.98, 0.95),
    ));

    scene
}

// ----------------------------------------------------
// Main: Render the baseline scene
// ----------------------------------------------------

fn main() {
    // ------------------------------------------------
    // Image resolution
    // ------------------------------------------------

    let width = 1280;
    let height = 720;

    let mut film = Film::new(width, height);

    // ------------------------------------------------
    // Create the scene
    // ------------------------------------------------

    let scene = create_scene();

    // ------------------------------------------------
    // Camera
    // ------------------------------------------------

    // The baseline uses a perspective pinhole camera.
    // We will preserve this camera position when
    // comparing the distributed ray tracing effects.
    let camera = Camera::new(
        Vec3::new(0.0, 4.0, 12.0),
        Vec3::new(0.0, 0.6, 0.0),
        Vec3::Y,
        40.0,
        film.aspect(),
    );

    // ------------------------------------------------
    // Create the output directory
    // ------------------------------------------------

    fs::create_dir_all("renders").expect("Failed to create renders directory");

    // ------------------------------------------------
    // Render the scene
    // ------------------------------------------------

    println!("CS116A Final Project");
    println!("Option D: Distributed Ray Tracing");
    println!("Rendering baseline scene...");
    println!("Resolution: {} x {}", width, height);

    // Start measuring rendering time
    let start = Instant::now();

    render(&camera, &mut film, &scene);

    // Measure rendering time
    let elapsed = start.elapsed();

    println!("Rendering time: {:.3} seconds", elapsed.as_secs_f64());

    // ------------------------------------------------
    // Save the rendered image
    // ------------------------------------------------

    film.save("renders/01_baseline.png");

    println!("Saved renders/01_baseline.png");
}
