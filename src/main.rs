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
// Reflection modes
// ----------------------------------------------------

#[derive(Clone, Copy)]
enum ReflectionMode {
    Disabled,
    Mirror,
    Glossy,
}

// ----------------------------------------------------
// Create the five-sphere scene
// ----------------------------------------------------

fn create_scene(
    use_area_light: bool,
    light_samples_per_axis: u32,
    reflection_mode: ReflectionMode,
) -> Scene {
    // Background color and ambient lighting
    let mut scene = Scene::new(Vec3::new(0.08, 0.10, 0.15), Vec3::splat(0.15));

    // ------------------------------------------------
    // Ground plane
    // ------------------------------------------------

    let mut ground_material = Material::new(Vec3::new(0.65, 0.65, 0.65), Vec3::splat(0.05), 16.0);

    // Configure ground reflection
    ground_material = match reflection_mode {
        ReflectionMode::Disabled => ground_material,

        ReflectionMode::Mirror => ground_material.with_reflection(0.35, 0.0),

        ReflectionMode::Glossy => ground_material.with_reflection(0.35, 0.08),
    };

    scene.add_shape(Plane::new(Mat4::IDENTITY, ground_material));

    // ------------------------------------------------
    // Sphere properties
    // ------------------------------------------------

    let radius = 0.75;

    // Sphere positions at different distances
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

    // Different reflection strengths
    let reflectivity_values = [0.10, 0.15, 0.20, 0.25, 0.30];

    // Different reflection roughness levels
    let roughness_values = [0.35, 0.25, 0.15, 0.08, 0.03];

    // ------------------------------------------------
    // Create the five spheres
    // ------------------------------------------------

    for i in 0..5 {
        let mut material = Material::new(
            colors[i],
            Vec3::splat(specular_strengths[i]),
            shininess_values[i],
        );

        // Configure reflection properties
        material = match reflection_mode {
            ReflectionMode::Disabled => material,

            ReflectionMode::Mirror => material.with_reflection(reflectivity_values[i], 0.0),

            ReflectionMode::Glossy => {
                material.with_reflection(reflectivity_values[i], roughness_values[i])
            }
        };

        // Scale and translate the unit sphere
        let transform =
            Mat4::from_translation(positions[i]) * Mat4::from_scale(Vec3::splat(radius));

        scene.add_shape(Sphere::new(transform, material));
    }

    // ------------------------------------------------
    // Lighting
    // ------------------------------------------------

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

    println!("Aperture radius: {:.3}", camera.aperture_radius);

    println!("Focus distance: {:.3}", camera.focus_distance);

    // Start measuring rendering time
    let start = Instant::now();

    render(camera, &mut film, scene, samples_per_axis);

    let elapsed = start.elapsed();

    println!("Rendering time: {:.3} seconds", elapsed.as_secs_f64());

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

    let point_scene = create_scene(false, 1, ReflectionMode::Disabled);

    let area_scene = create_scene(true, 4, ReflectionMode::Disabled);

    let mirror_scene = create_scene(true, 4, ReflectionMode::Mirror);

    let glossy_scene = create_scene(true, 4, ReflectionMode::Glossy);

    // ------------------------------------------------
    // Original pinhole camera
    // ------------------------------------------------

    let camera = Camera::new(
        Vec3::new(0.0, 4.0, 12.0),
        Vec3::new(0.0, 0.6, 0.0),
        Vec3::Y,
        40.0,
        aspect,
    );

    // ------------------------------------------------
    // Calculate focus distances
    // ------------------------------------------------

    let radius = 0.75;

    let near_focus = camera.focus_distance_to(Vec3::new(-3.0, radius, 3.0)) - radius;

    let middle_focus = camera.focus_distance_to(Vec3::new(0.0, radius, 0.0)) - radius;

    let far_focus = camera.focus_distance_to(Vec3::new(3.0, radius, -3.0)) - radius;

    // ------------------------------------------------
    // Create thin-lens cameras
    // ------------------------------------------------

    let aperture_radius = 0.85;

    let near_camera = camera
        .clone()
        .with_depth_of_field(aperture_radius, near_focus);

    let middle_camera = camera
        .clone()
        .with_depth_of_field(aperture_radius, middle_focus);

    let far_camera = camera
        .clone()
        .with_depth_of_field(aperture_radius, far_focus);

    // ------------------------------------------------
    // Create the output directory
    // ------------------------------------------------

    fs::create_dir_all("renders").expect("Failed to create renders directory");

    println!("CS116A Final Project");
    println!("Option D: Distributed Ray Tracing");

    // ------------------------------------------------
    // Command-line rendering options
    // ------------------------------------------------

    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("all"));

    if mode != "all" && mode != "reflection" {
        eprintln!("Usage: cargo run --release -- [all|reflection]");
        return;
    }

    // ------------------------------------------------
    // Previous comparison images
    // ------------------------------------------------

    if mode == "all" {
        // Image 1: Baseline
        render_image(
            &camera,
            &point_scene,
            width,
            height,
            1,
            "renders/01_baseline.png",
        );

        // Image 2: Jittered supersampling
        render_image(
            &camera,
            &point_scene,
            width,
            height,
            4,
            "renders/02_antialiasing.png",
        );

        // Image 3: Soft shadows
        render_image(
            &camera,
            &area_scene,
            width,
            height,
            4,
            "renders/03_soft_shadows.png",
        );

        // Image 4: Near focus
        render_image(
            &near_camera,
            &area_scene,
            width,
            height,
            8,
            "renders/04_focus_near.png",
        );

        // Image 5: Middle focus
        render_image(
            &middle_camera,
            &area_scene,
            width,
            height,
            8,
            "renders/05_focus_middle.png",
        );

        // Image 6: Far focus
        render_image(
            &far_camera,
            &area_scene,
            width,
            height,
            8,
            "renders/06_focus_far.png",
        );
    }

    // ------------------------------------------------
    // Image 7: No reflection
    // ------------------------------------------------

    // 64 camera samples and 16 light samples
    // Pinhole camera for controlled comparison
    render_image(
        &camera,
        &area_scene,
        width,
        height,
        8,
        "renders/07_no_reflection.png",
    );

    // ------------------------------------------------
    // Image 8: Mirror reflection
    // ------------------------------------------------

    render_image(
        &camera,
        &mirror_scene,
        width,
        height,
        8,
        "renders/08_mirror_reflection.png",
    );

    // ------------------------------------------------
    // Image 9: Glossy reflection
    // ------------------------------------------------

    render_image(
        &camera,
        &glossy_scene,
        width,
        height,
        8,
        "renders/09_glossy_reflection.png",
    );

    println!();
    println!("Finished rendering comparison images.");
}
