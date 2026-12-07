mod camera;
mod film;
mod light;
mod material;
mod plane;
mod ray;
mod render;
mod sampling;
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
use light::{AreaLight, PointLight};
use material::Material;
use plane::Plane;
use render::render;
use scene::Scene;
use sphere::Sphere;

// ----------------------------------------------------
// Create the five-sphere scene
// ----------------------------------------------------

fn create_scene(use_area_light: bool, light_samples_per_axis: u32) -> Scene {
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
    // Lighting
    // ------------------------------------------------

    // Preserve the original light position
    // and intensity for fair comparisons.
    let light_position = Vec3::new(-4.0, 7.0, 5.0);

    let light_intensity = Vec3::new(1.0, 0.98, 0.95);

    if use_area_light {
        // Rectangular area light
        // Width = 4 units
        // Depth = 3 units
        scene.add_area_light(AreaLight::new(
            light_position,
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 3.0),
            light_intensity,
            light_samples_per_axis,
        ));
    } else {
        // Original point light
        scene.add_light(PointLight::new(light_position, light_intensity));
    }

    scene
}

// ----------------------------------------------------
// Render and measure one image
// ----------------------------------------------------

fn render_image(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    samples_per_axis: u32,
    filename: &str,
) {
    let mut film = Film::new(width, height);

    let samples_per_pixel = samples_per_axis * samples_per_axis;

    // Count light samples per shading point
    let light_samples = scene.lights.len() as u32
        + scene
            .area_lights
            .iter()
            .map(|light| light.sample_count())
            .sum::<u32>();

    println!();
    println!("Rendering {}", filename);
    println!("Resolution: {} x {}", width, height);
    println!("Samples per pixel: {}", samples_per_pixel);
    println!("Light samples: {}", light_samples);

    // Start measuring rendering time
    let start = Instant::now();

    render(camera, &mut film, scene, samples_per_axis);

    // Measure rendering time
    let elapsed = start.elapsed();

    println!("Rendering time: {:.3} seconds", elapsed.as_secs_f64());

    // Save the rendered image
    film.save(filename);

    println!("Saved {}", filename);
}

// ----------------------------------------------------
// Main: Render comparison images
// ----------------------------------------------------

fn main() {
    // ------------------------------------------------
    // Image resolution
    // ------------------------------------------------

    let width = 1280;
    let height = 720;

    let aspect = width as f32 / height as f32;

    // ------------------------------------------------
    // Create the scenes
    // ------------------------------------------------

    // Original point-light scene
    let point_scene = create_scene(false, 1);

    // Area-light scene with 4 x 4 light samples
    let area_scene = create_scene(true, 4);

    // ------------------------------------------------
    // Camera
    // ------------------------------------------------

    // Preserve the same camera for all renders
    // to ensure a fair comparison.
    let camera = Camera::new(
        Vec3::new(0.0, 4.0, 12.0),
        Vec3::new(0.0, 0.6, 0.0),
        Vec3::Y,
        40.0,
        aspect,
    );

    // ------------------------------------------------
    // Create the output directory
    // ------------------------------------------------

    fs::create_dir_all("renders").expect("Failed to create renders directory");

    println!("CS116A Final Project");
    println!("Option D: Distributed Ray Tracing");

    // ------------------------------------------------
    // Image 1: Baseline
    // ------------------------------------------------

    // One ray through the center of each pixel
    // with a point light.
    render_image(
        &camera,
        &point_scene,
        width,
        height,
        1,
        "renders/01_baseline.png",
    );

    // ------------------------------------------------
    // Image 2: Jittered supersampling
    // ------------------------------------------------

    // 16 camera samples per pixel
    // with a point light.
    render_image(
        &camera,
        &point_scene,
        width,
        height,
        4,
        "renders/02_antialiasing.png",
    );

    // ------------------------------------------------
    // Image 3: Soft shadows
    // ------------------------------------------------

    // 16 camera samples per pixel
    // and 16 area-light samples per shading point.
    render_image(
        &camera,
        &area_scene,
        width,
        height,
        4,
        "renders/03_soft_shadows.png",
    );

    println!();
    println!("Finished rendering comparison images.");
}
