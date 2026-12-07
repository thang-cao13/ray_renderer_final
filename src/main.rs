mod camera;
mod film;
mod light;
mod material;
mod plane;
mod ray;
mod rectangle;
mod render;
mod sampling;
mod scene;
mod shading;
mod shape;
mod sphere;
mod texture;

use std::fs;
use std::fs::File;
use std::io::Write;
use std::time::Instant;

use glam::{Mat4, Vec3};
use image::{Rgb, RgbImage};

use camera::Camera;
use film::Film;
use light::{AreaLight, PointLight};
use material::Material;
use plane::Plane;
use rectangle::Rectangle;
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
    Hero,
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

        ReflectionMode::Hero => ground_material.with_reflection(0.35, 0.05),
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

            ReflectionMode::Glossy | ReflectionMode::Hero => {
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
// Create the studio scene with a visible ceiling light
// ----------------------------------------------------

fn create_studio_scene(distributed: bool, light_samples_per_axis: u32) -> Scene {
    // Neutral warm-gray studio background
    let mut scene = Scene::new(Vec3::new(0.30, 0.28, 0.26), Vec3::splat(0.28));

    // ------------------------------------------------
    // Ground plane
    // ------------------------------------------------

    let mut ground_material = Material::new(Vec3::new(0.72, 0.69, 0.65), Vec3::splat(0.03), 16.0);

    if distributed {
        ground_material = ground_material.with_reflection(0.08, 0.12);
    }

    scene.add_shape(Plane::new(Mat4::IDENTITY, ground_material));

    // ------------------------------------------------
    // Studio backdrop
    // ------------------------------------------------

    // A vertical plane behind the spheres
    // replaces the empty background.
    let backdrop_material = Material::new(Vec3::new(0.32, 0.30, 0.28), Vec3::ZERO, 1.0);

    // Rotate the horizontal plane into a vertical wall
    // and position it behind the last sphere.
    let backdrop_transform = Mat4::from_translation(Vec3::new(0.0, 0.0, -12.0))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);

    scene.add_shape(Plane::new(backdrop_transform, backdrop_material));

    // ------------------------------------------------
    // Sphere properties
    // ------------------------------------------------

    let radius = 0.75;

    // Position spheres at different distances
    let positions = [
        Vec3::new(-3.0, radius, 3.0),
        Vec3::new(-1.5, radius, 1.5),
        Vec3::new(0.0, radius, 0.0),
        Vec3::new(1.5, radius, -1.5),
        Vec3::new(3.0, radius, -3.0),
    ];

    // Colors inspired by the reference image
    let colors = [
        Vec3::new(0.90, 0.035, 0.035),
        Vec3::new(1.00, 0.55, 0.035),
        Vec3::new(0.42, 0.82, 0.045),
        Vec3::new(0.065, 0.25, 0.90),
        Vec3::new(0.55, 0.065, 0.75),
    ];

    // Specular strengths
    let specular_strengths = [0.20, 0.25, 0.30, 0.35, 0.40];

    // Blinn-Phong exponents
    let shininess_values = [64.0, 96.0, 128.0, 160.0, 200.0];

    // Reflection strengths
    let reflectivity_values = [0.20, 0.22, 0.25, 0.28, 0.30];

    // Glossy reflection roughness
    let roughness_values = [0.025, 0.035, 0.045, 0.055, 0.065];

    // ------------------------------------------------
    // Create the five spheres
    // ------------------------------------------------

    for i in 0..5 {
        let roughness = if distributed {
            roughness_values[i]
        } else {
            0.0
        };

        let material = Material::new(
            colors[i],
            Vec3::splat(specular_strengths[i]),
            shininess_values[i],
        )
        .with_reflection(reflectivity_values[i], roughness);

        let transform =
            Mat4::from_translation(positions[i]) * Mat4::from_scale(Vec3::splat(radius));

        scene.add_shape(Sphere::new(transform, material));
    }

    // ------------------------------------------------
    // Rectangular ceiling light properties
    // ------------------------------------------------

    let light_center = Vec3::new(-0.5, 3.6, 2.8);

    let light_width = 5.0;
    let light_depth = 1.5;

    // Slightly warm white illumination
    let light_intensity = Vec3::new(1.0, 0.97, 0.93);

    // ------------------------------------------------
    // Visible emissive ceiling rectangle
    // ------------------------------------------------

    let ceiling_material =
        Material::new(Vec3::ZERO, Vec3::ZERO, 1.0).with_emission(Vec3::new(5.0, 4.8, 4.5));

    // Scale the canonical rectangle and translate it
    // to the ceiling light position.
    let ceiling_transform = Mat4::from_translation(light_center)
        * Mat4::from_scale(Vec3::new(light_width, 1.0, light_depth));

    scene.add_shape(Rectangle::new(ceiling_transform, ceiling_material));

    // ------------------------------------------------
    // Configure illumination
    // ------------------------------------------------

    if distributed {
        // Sample positions across the same rectangle
        // used for the visible ceiling light.
        scene.add_area_light(AreaLight::new(
            light_center,
            Vec3::new(light_width, 0.0, 0.0),
            Vec3::new(0.0, 0.0, light_depth),
            light_intensity,
            light_samples_per_axis,
        ));
    } else {
        // Point light for the hard-shadow comparison
        scene.add_light(PointLight::new(light_center, light_intensity));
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
) -> f64 {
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

    // Measure rendering time before saving
    let elapsed = start.elapsed().as_secs_f64();

    println!("Rendering time: {:.3} seconds", elapsed);

    film.save(filename);

    println!("Saved {}", filename);

    elapsed
}

// ----------------------------------------------------
// Calculate image error against a reference
// ----------------------------------------------------

fn calculate_rmse(filename: &str, reference_filename: &str) -> f64 {
    let image = image::open(filename)
        .expect("Failed to open comparison image")
        .to_rgb8();

    let reference = image::open(reference_filename)
        .expect("Failed to open reference image")
        .to_rgb8();

    assert_eq!(image.dimensions(), reference.dimensions());

    let mut squared_error = 0.0f64;
    let mut count = 0u64;

    // Compare every RGB channel
    for (pixel, reference_pixel) in image.pixels().zip(reference.pixels()) {
        for channel in 0..3 {
            let value = pixel[channel] as f64 / 255.0;

            let reference_value = reference_pixel[channel] as f64 / 255.0;

            let difference = value - reference_value;

            squared_error += difference * difference;

            count += 1;
        }
    }

    // Root mean squared error
    (squared_error / count as f64).sqrt()
}

// ----------------------------------------------------
// Create a noise comparison strip
// ----------------------------------------------------

fn create_noise_comparison() {
    let filenames = [
        "renders/10_noise_1.png",
        "renders/11_noise_4.png",
        "renders/12_noise_16.png",
        "renders/13_noise_64.png",
    ];

    // Crop around the red sphere and its shadow
    let crop_x = 200;
    let crop_y = 320;

    let crop_width = 280;
    let crop_height = 250;

    let gap = 12;

    let strip_width = crop_width * 4 + gap * 3;

    let strip_height = crop_height;

    // Dark separators between comparison panels
    let mut strip = RgbImage::from_pixel(strip_width, strip_height, Rgb([25, 25, 25]));

    for (index, filename) in filenames.iter().enumerate() {
        let image = image::open(filename)
            .expect("Failed to open noise image")
            .to_rgb8();

        assert!(crop_x + crop_width <= image.width());

        assert!(crop_y + crop_height <= image.height());

        let offset_x = index as u32 * (crop_width + gap);

        // Copy the same region from every image
        for y in 0..crop_height {
            for x in 0..crop_width {
                let pixel = image.get_pixel(crop_x + x, crop_y + y);

                strip.put_pixel(offset_x + x, y, *pixel);
            }
        }
    }

    strip
        .save("renders/14_noise_comparison.png")
        .expect("Failed to save noise comparison");

    println!();
    println!("Saved renders/14_noise_comparison.png");

    println!("Panel order: 1, 4, 16, 64 light samples");
}

// ----------------------------------------------------
// Noise-versus-samples experiment
// ----------------------------------------------------

fn render_noise_experiment(camera: &Camera, width: u32, height: u32) {
    println!();
    println!("Noise-versus-samples experiment");

    // ------------------------------------------------
    // High-sample reference image
    // ------------------------------------------------

    let reference_scene = create_scene(true, 16, ReflectionMode::Disabled);

    let reference_filename = "renders/noise_reference_256.png";

    render_image(
        camera,
        &reference_scene,
        width,
        height,
        1,
        reference_filename,
    );

    // ------------------------------------------------
    // Create benchmark CSV
    // ------------------------------------------------

    let mut csv =
        File::create("benchmarks/noise_benchmark.csv").expect("Failed to create benchmark file");

    writeln!(
        csv,
        "resolution,camera_samples,light_samples,\
         run_1_seconds,run_2_seconds,run_3_seconds,\
         average_seconds,rmse,triangles,threads"
    )
    .expect("Failed to write CSV header");

    // ------------------------------------------------
    // Experiment configurations
    // ------------------------------------------------

    let configurations = [
        (1, "renders/10_noise_1.png"),
        (2, "renders/11_noise_4.png"),
        (4, "renders/12_noise_16.png"),
        (8, "renders/13_noise_64.png"),
    ];

    for (samples_per_axis, filename) in configurations {
        let scene = create_scene(true, samples_per_axis, ReflectionMode::Disabled);

        let light_samples = samples_per_axis * samples_per_axis;

        let mut times = [0.0f64; 3];

        // Repeat each experiment three times
        for run in 0..3 {
            println!();
            println!("Benchmark run {} of 3", run + 1);

            times[run] = render_image(camera, &scene, width, height, 1, filename);
        }

        // Calculate average rendering time
        let average = times.iter().sum::<f64>() / times.len() as f64;

        // Calculate error against reference
        let rmse = calculate_rmse(filename, reference_filename);

        println!();
        println!("Light samples: {}", light_samples);

        println!("Average rendering time: {:.6} seconds", average);

        println!("RMSE: {:.6}", rmse);

        writeln!(
            csv,
            "{}x{},{},{},{:.6},{:.6},{:.6},\
             {:.6},{:.6},{},{}",
            width, height, 1, light_samples, times[0], times[1], times[2], average, rmse, 0, 1,
        )
        .expect("Failed to write benchmark results");
    }

    // Generate comparison strip
    create_noise_comparison();

    println!();
    println!("Saved benchmarks/noise_benchmark.csv");
}

// ----------------------------------------------------
// High-quality depth-of-field comparison
// ----------------------------------------------------

fn render_high_quality_dof(camera: &Camera, scene: &Scene, width: u32, height: u32) {
    println!();
    println!("High-quality depth-of-field comparison");

    let radius = 0.75;

    // Focus on the center depth of each sphere
    let near_focus = camera.focus_distance_to(Vec3::new(-3.0, radius, 3.0));

    let middle_focus = camera.focus_distance_to(Vec3::new(0.0, radius, 0.0));

    let far_focus = camera.focus_distance_to(Vec3::new(3.0, radius, -3.0));

    // Smaller aperture for more controlled blur
    let aperture_radius = 0.65;

    // 16 x 16 = 256 camera samples per pixel
    let samples_per_axis = 16;

    // ------------------------------------------------
    // Configure comparison cameras
    // ------------------------------------------------

    let disabled_camera = camera.clone().with_depth_of_field(0.0, middle_focus);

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
    // Create benchmark CSV
    // ------------------------------------------------

    let mut csv =
        File::create("benchmarks/depth_of_field.csv").expect("Failed to create DOF benchmark file");

    writeln!(
        csv,
        "image,resolution,camera_samples,\
         light_samples,aperture_radius,\
         focus_distance,render_time_seconds,\
         triangles,threads"
    )
    .expect("Failed to write CSV header");

    let configurations = [
        (&disabled_camera, "renders/16_dof_disabled.png"),
        (&near_camera, "renders/17_dof_near_hq.png"),
        (&middle_camera, "renders/18_dof_middle_hq.png"),
        (&far_camera, "renders/19_dof_far_hq.png"),
    ];

    let light_samples = scene.lights.len() as u32
        + scene
            .area_lights
            .iter()
            .map(|light| light.sample_count())
            .sum::<u32>();

    // Render each depth-of-field configuration
    for (dof_camera, filename) in configurations {
        let elapsed = render_image(dof_camera, scene, width, height, samples_per_axis, filename);

        writeln!(
            csv,
            "{},{}x{},{},{},{:.3},{:.3},{:.6},{},{}",
            filename,
            width,
            height,
            samples_per_axis * samples_per_axis,
            light_samples,
            dof_camera.aperture_radius,
            dof_camera.focus_distance,
            elapsed,
            0,
            1,
        )
        .expect("Failed to write DOF benchmark");
    }

    println!();
    println!("Saved benchmarks/depth_of_field.csv");
}

// ----------------------------------------------------
// Final hero image and before-and-after comparison
// ----------------------------------------------------

fn render_hero() {
    println!();
    println!("Final hero image");

    // Full HD resolution
    let width = 1920;
    let height = 1080;

    let aspect = width as f32 / height as f32;

    // Original camera position and field of view
    let camera = Camera::new(
        Vec3::new(0.0, 4.0, 12.0),
        Vec3::new(0.0, 0.6, 0.0),
        Vec3::Y,
        40.0,
        aspect,
    );

    // ------------------------------------------------
    // Create before-and-after scenes
    // ------------------------------------------------

    // Original renderer:
    // Point light and no reflection
    let before_scene = create_scene(false, 1, ReflectionMode::Disabled);

    // Distributed ray tracing:
    // Area light and glossy reflection
    let hero_scene = create_scene(true, 4, ReflectionMode::Hero);

    // ------------------------------------------------
    // Configure the hero camera
    // ------------------------------------------------

    // Focus on the green sphere
    let focus_distance = camera.focus_distance_to(Vec3::new(0.0, 0.75, 0.0));

    let hero_camera = camera.clone().with_depth_of_field(0.65, focus_distance);

    // ------------------------------------------------
    // Render the before image
    // ------------------------------------------------

    let before_time = render_image(
        &camera,
        &before_scene,
        width,
        height,
        1,
        "renders/20_hero_before.png",
    );

    // ------------------------------------------------
    // Render the final hero image
    // ------------------------------------------------

    // 256 camera samples per pixel
    // 16 area-light samples per shading point
    // Thin-lens camera
    // Glossy reflection
    let hero_time = render_image(
        &hero_camera,
        &hero_scene,
        width,
        height,
        16,
        "renders/15_hero.png",
    );

    // ------------------------------------------------
    // Save hero rendering measurements
    // ------------------------------------------------

    let mut csv = File::create("benchmarks/hero_benchmark.csv")
        .expect("Failed to create hero benchmark file");

    writeln!(
        csv,
        "image,resolution,camera_samples,\
         light_samples,aperture_radius,\
         reflection,render_time_seconds,\
         triangles,threads"
    )
    .expect("Failed to write CSV header");

    writeln!(
        csv,
        "before,1920x1080,1,1,0.0,\
         disabled,{:.6},0,1",
        before_time,
    )
    .expect("Failed to write baseline result");

    writeln!(
        csv,
        "hero,1920x1080,256,16,0.65,\
         glossy,{:.6},0,1",
        hero_time,
    )
    .expect("Failed to write hero result");

    println!();
    println!("Saved benchmarks/hero_benchmark.csv");

    println!("Hero rendering completed.");
}

// ----------------------------------------------------
// Render the studio before-and-after comparison
// ----------------------------------------------------

fn render_studio(preview: bool) {
    println!();
    println!("Studio scene with visible ceiling light");

    // ------------------------------------------------
    // Image resolution and sample count
    // ------------------------------------------------

    let (width, height, samples_per_axis) = if preview {
        (960, 540, 8)
    } else {
        (2560, 1440, 16)
    };

    let aspect = width as f32 / height as f32;

    // ------------------------------------------------
    // Create the studio scenes
    // ------------------------------------------------

    let before_scene = create_studio_scene(false, 1);

    let studio_scene = create_studio_scene(true, 4);

    // ------------------------------------------------
    // Lower camera angle
    // ------------------------------------------------

    let camera = Camera::new(
        Vec3::new(0.0, 1.5, 9.5),
        Vec3::new(0.0, 1.5, 0.0),
        Vec3::Y,
        45.0,
        aspect,
    );

    // ------------------------------------------------
    // Focus on the red sphere
    // ------------------------------------------------

    let focus_distance = camera.focus_distance_to(Vec3::new(-3.0, 0.75, 3.0));

    let aperture_radius = 0.25;

    let studio_camera = camera
        .clone()
        .with_depth_of_field(aperture_radius, focus_distance);

    // ------------------------------------------------
    // Select output filenames
    // ------------------------------------------------

    let before_filename = if preview {
        "renders/studio_before_preview.png"
    } else {
        "renders/21_studio_before.png"
    };

    let hero_filename = if preview {
        "renders/studio_hero_preview.png"
    } else {
        "renders/22_studio_hero.png"
    };

    // ------------------------------------------------
    // Render before image
    // ------------------------------------------------

    // Point light
    // Pinhole camera
    // Sharp mirror reflections
    // One camera sample per pixel
    let before_time = render_image(&camera, &before_scene, width, height, 1, before_filename);

    // ------------------------------------------------
    // Render studio hero image
    // ------------------------------------------------

    // Jittered supersampling
    // Rectangular area light
    // Thin-lens camera
    // Glossy reflection
    let hero_time = render_image(
        &studio_camera,
        &studio_scene,
        width,
        height,
        samples_per_axis,
        hero_filename,
    );

    // ------------------------------------------------
    // Save final studio benchmark
    // ------------------------------------------------

    if !preview {
        let mut csv = File::create("benchmarks/studio_benchmark.csv")
            .expect("Failed to create studio benchmark");

        writeln!(
            csv,
            "image,resolution,camera_samples,\
             light_samples,aperture_radius,\
             reflection,render_time_seconds,\
             triangles,threads"
        )
        .expect("Failed to write CSV header");

        writeln!(
            csv,
            "studio_before,{}x{},1,1,0.0,\
             mirror,{:.6},0,1",
            width, height, before_time,
        )
        .expect("Failed to write baseline");

        writeln!(
            csv,
            "studio_hero,{}x{},{},16,{:.2},\
             glossy,{:.6},0,1",
            width,
            height,
            samples_per_axis * samples_per_axis,
            aperture_radius,
            hero_time,
        )
        .expect("Failed to write hero result");

        println!("Saved benchmarks/studio_benchmark.csv");
    }

    println!();
    println!("Studio rendering completed.");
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
    // Original focus distances
    // ------------------------------------------------

    // Preserve the original depth-of-field
    // settings for the previous comparison images.
    let radius = 0.75;

    let near_focus = camera.focus_distance_to(Vec3::new(-3.0, radius, 3.0)) - radius;

    let middle_focus = camera.focus_distance_to(Vec3::new(0.0, radius, 0.0)) - radius;

    let far_focus = camera.focus_distance_to(Vec3::new(3.0, radius, -3.0)) - radius;

    // ------------------------------------------------
    // Original thin-lens cameras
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
    // Create output directories
    // ------------------------------------------------

    fs::create_dir_all("renders").expect("Failed to create renders directory");

    fs::create_dir_all("benchmarks").expect("Failed to create benchmarks directory");

    println!("CS116A Final Project");
    println!("Option D: Distributed Ray Tracing");

    // ------------------------------------------------
    // Command-line rendering options
    // ------------------------------------------------

    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("all"));

    if !matches!(
        mode.as_str(),
        "all"
            | "basic"
            | "reflection"
            | "noise"
            | "dof"
            | "hero"
            | "final"
            | "studio"
            | "studio-preview"
    ) {
        eprintln!(
            "Usage: cargo run --release -- \
             [all|basic|reflection|noise|dof|hero|\
             final|studio|studio-preview]"
        );

        return;
    }

    // ------------------------------------------------
    // Studio preview
    // ------------------------------------------------

    if mode == "studio-preview" {
        render_studio(true);
        return;
    }

    // ------------------------------------------------
    // Final studio rendering
    // ------------------------------------------------

    if mode == "studio" {
        render_studio(false);
        return;
    }

    // ------------------------------------------------
    // Original comparison images
    // ------------------------------------------------

    if mode == "all" || mode == "basic" {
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
    // Reflection comparison images
    // ------------------------------------------------

    if mode == "all" || mode == "reflection" {
        // Image 7: No reflection
        render_image(
            &camera,
            &area_scene,
            width,
            height,
            8,
            "renders/07_no_reflection.png",
        );

        // Image 8: Mirror reflection
        render_image(
            &camera,
            &mirror_scene,
            width,
            height,
            8,
            "renders/08_mirror_reflection.png",
        );

        // Image 9: Glossy reflection
        render_image(
            &camera,
            &glossy_scene,
            width,
            height,
            8,
            "renders/09_glossy_reflection.png",
        );
    }

    // ------------------------------------------------
    // Noise-versus-samples experiment
    // ------------------------------------------------

    if mode == "all" || mode == "noise" {
        render_noise_experiment(&camera, width, height);
    }

    // ------------------------------------------------
    // High-quality depth-of-field comparison
    // ------------------------------------------------

    if mode == "all" || mode == "dof" || mode == "final" {
        render_high_quality_dof(&camera, &area_scene, width, height);
    }

    // ------------------------------------------------
    // Final hero image
    // ------------------------------------------------

    if mode == "all" || mode == "hero" || mode == "final" {
        render_hero();
    }

    // ------------------------------------------------
    // Include the studio images when rendering all
    // ------------------------------------------------

    if mode == "all" {
        render_studio(false);
    }

    println!();
    println!("Finished rendering.");
}
