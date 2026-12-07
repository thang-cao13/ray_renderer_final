use glam::{Vec2, Vec3};

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::camera::Camera;
use crate::film::Film;
use crate::sampling::{jittered_sample, sample_unit_disk};
use crate::scene::Scene;
use crate::shading::shade_pixel;

// ----------------------------------------------------
// Render the entire scene into the film
// ----------------------------------------------------

pub fn render(camera: &Camera, film: &mut Film, scene: &Scene, samples_per_axis: u32) {
    let width = film.width();
    let height = film.height();

    // Avoid division by zero
    if width == 0 || height == 0 {
        return;
    }

    // At least one sample is required
    assert!(samples_per_axis > 0);

    // Total number of samples per pixel
    let samples_per_pixel = samples_per_axis * samples_per_axis;

    // Separate random generators for camera,
    // light, and aperture sampling.
    let mut camera_rng = StdRng::seed_from_u64(42);

    let mut light_rng = StdRng::seed_from_u64(123);

    let mut lens_rng = StdRng::seed_from_u64(456);

    // Process every pixel in the image
    for y in 0..height {
        for x in 0..width {
            let mut accumulated_color = Vec3::ZERO;

            // ----------------------------------------
            // Jittered stratified supersampling
            // ----------------------------------------

            for sample_y in 0..samples_per_axis {
                for sample_x in 0..samples_per_axis {
                    // Use the center of the pixel
                    // for the original baseline renderer
                    let offset = if samples_per_axis == 1 {
                        Vec2::splat(0.5)
                    } else {
                        jittered_sample(sample_x, sample_y, samples_per_axis, &mut camera_rng)
                    };

                    // --------------------------------
                    // Normalized pixel coordinates
                    // --------------------------------

                    let u = (x as f32 + offset.x) / width as f32;

                    // Flip vertical image coordinates
                    let v = 1.0 - (y as f32 + offset.y) / height as f32;

                    // --------------------------------
                    // Circular aperture sampling
                    // --------------------------------

                    let lens_sample = if camera.aperture_radius > 0.0 {
                        sample_unit_disk(&mut lens_rng)
                    } else {
                        Vec2::ZERO
                    };

                    // --------------------------------
                    // Generate a thin-lens camera ray
                    // --------------------------------

                    let ray = camera.get_sampled_ray(u, v, lens_sample);

                    // --------------------------------
                    // Find the closest intersection
                    // --------------------------------

                    let color = if let Some(hit) = scene.hit(&ray) {
                        shade_pixel(&hit, &ray, scene, &mut light_rng)
                    } else {
                        scene.background
                    };

                    // Accumulate the sample color
                    accumulated_color += color;
                }
            }

            // ----------------------------------------
            // Average all sample colors
            // ----------------------------------------

            let final_color = accumulated_color / samples_per_pixel as f32;

            // ----------------------------------------
            // Store the final pixel color
            // ----------------------------------------

            film.set_pixel(x, y, final_color.clamp(Vec3::ZERO, Vec3::ONE));
        }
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

    // Test rendering only the background
    #[test]
    fn test_render_background() {
        let background = Vec3::new(0.1, 0.2, 0.3);

        let scene = Scene::new(background, Vec3::ZERO);

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film = Film::new(4, 4);

        render(&camera, &mut film, &scene, 1);

        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(film.get_pixel(x, y), background);
            }
        }
    }

    // Test that a sphere appears in the image
    #[test]
    fn test_render_sphere() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.2));

        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film = Film::new(5, 5);

        render(&camera, &mut film, &scene, 1);

        let center = film.get_pixel(2, 2);

        assert!((center - Vec3::splat(0.2)).length() < 1e-5);

        assert_eq!(film.get_pixel(0, 0), Vec3::ZERO);
    }

    // Test that rendering produces finite colors
    #[test]
    fn test_render_finite_colors() {
        let mut scene = Scene::new(Vec3::new(0.05, 0.05, 0.1), Vec3::splat(0.1));

        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::new(0.8, 0.3, 0.2), Vec3::ONE, 32.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film = Film::new(8, 8);

        render(&camera, &mut film, &scene, 4);

        for y in 0..film.height() {
            for x in 0..film.width() {
                let color = film.get_pixel(x, y);

                assert!(color.is_finite());
                assert!(color.min_element() >= 0.0);
                assert!(color.max_element() <= 1.0);
            }
        }
    }

    // Test that supersampling preserves
    // a constant background color
    #[test]
    fn test_supersampled_background() {
        let background = Vec3::new(0.1, 0.2, 0.3);

        let scene = Scene::new(background, Vec3::ZERO);

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film = Film::new(4, 4);

        render(&camera, &mut film, &scene, 4);

        for y in 0..4 {
            for x in 0..4 {
                let color = film.get_pixel(x, y);

                assert!((color - background).length() < 1e-5);
            }
        }
    }

    // Test that jittered supersampling blends
    // foreground and background at sphere edges
    #[test]
    fn test_antialiasing_edge() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ONE);

        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film = Film::new(16, 16);

        render(&camera, &mut film, &scene, 4);

        let mut found_partial_pixel = false;

        for y in 0..film.height() {
            for x in 0..film.width() {
                let color = film.get_pixel(x, y);

                if color.x > 0.0 && color.x < 1.0 {
                    found_partial_pixel = true;
                }
            }
        }

        assert!(found_partial_pixel);
    }

    // Test reproducible rendering
    #[test]
    fn test_reproducible_render() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.2));

        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film1 = Film::new(16, 16);
        let mut film2 = Film::new(16, 16);

        render(&camera, &mut film1, &scene, 4);
        render(&camera, &mut film2, &scene, 4);

        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(film1.get_pixel(x, y), film2.get_pixel(x, y),);
            }
        }
    }

    // Test that depth of field produces valid colors
    #[test]
    fn test_depth_of_field_render() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::splat(0.2));

        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0)
            .with_depth_of_field(0.5, 5.0);

        let mut film = Film::new(16, 16);

        render(&camera, &mut film, &scene, 4);

        for y in 0..film.height() {
            for x in 0..film.width() {
                let color = film.get_pixel(x, y);

                assert!(color.is_finite());
                assert!(color.min_element() >= 0.0);
                assert!(color.max_element() <= 1.0);
            }
        }
    }

    // Test reproducible thin-lens rendering
    #[test]
    fn test_reproducible_depth_of_field() {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ONE);

        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0)
            .with_depth_of_field(0.5, 8.0);

        let mut film1 = Film::new(16, 16);
        let mut film2 = Film::new(16, 16);

        render(&camera, &mut film1, &scene, 4);
        render(&camera, &mut film2, &scene, 4);

        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(film1.get_pixel(x, y), film2.get_pixel(x, y),);
            }
        }
    }
}
