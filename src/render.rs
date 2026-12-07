use glam::Vec3;

use crate::camera::Camera;
use crate::film::Film;
use crate::scene::Scene;
use crate::shading::shade_pixel;

// Render the entire scene into the film
pub fn render(camera: &Camera, film: &mut Film, scene: &Scene) {
    let width = film.width();
    let height = film.height();

    // Avoid division by zero
    if width == 0 || height == 0 {
        return;
    }

    // Process every pixel in the image
    for y in 0..height {
        for x in 0..width {
            // ----------------------------------------
            // Calculate normalized pixel coordinates
            // ----------------------------------------

            // Sample the center of each pixel
            let u = (x as f32 + 0.5) / width as f32;

            // Flip vertical image coordinates
            let v = 1.0 - (y as f32 + 0.5) / height as f32;

            // ----------------------------------------
            // Generate a primary camera ray
            // ----------------------------------------

            let ray = camera.get_ray(u, v);

            // ----------------------------------------
            // Find the closest intersection
            // ----------------------------------------

            let color = if let Some(hit) = scene.hit(&ray) {
                shade_pixel(&hit, &ray, scene)
            } else {
                scene.background
            };

            // ----------------------------------------
            // Store the pixel color
            // ----------------------------------------

            film.set_pixel(x, y, color.clamp(Vec3::ZERO, Vec3::ONE));
        }
    }
}

// Unit tests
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

        render(&camera, &mut film, &scene);

        // Every pixel should equal the background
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

        // White sphere at the origin
        scene.add_shape(Sphere::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::ZERO, 1.0),
        ));

        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 45.0, 1.0);

        let mut film = Film::new(5, 5);

        render(&camera, &mut film, &scene);

        // Center pixel should hit the sphere
        let center = film.get_pixel(2, 2);

        assert!((center - Vec3::splat(0.2)).length() < 1e-5);

        // Corner pixel should see black background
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

        render(&camera, &mut film, &scene);

        for y in 0..film.height() {
            for x in 0..film.width() {
                let color = film.get_pixel(x, y);

                assert!(color.is_finite());
                assert!(color.min_element() >= 0.0);
                assert!(color.max_element() <= 1.0);
            }
        }
    }
}
