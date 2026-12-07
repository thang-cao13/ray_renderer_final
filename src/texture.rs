use glam::{Vec2, Vec3};

// Image texture stored as RGB colors
#[derive(Debug)]
pub struct Texture {
    width: usize,
    height: usize,
    texels: Vec<Vec3>,
}

impl Texture {
    // Load a texture from an image file
    pub fn load(filename: &str) -> Result<Texture, image::ImageError> {
        let image = image::open(filename)?.to_rgb8();

        let width = image.width() as usize;
        let height = image.height() as usize;

        // Convert RGB bytes to values between 0 and 1
        let texels = image
            .pixels()
            .map(|pixel| {
                Vec3::new(
                    pixel[0] as f32 / 255.0,
                    pixel[1] as f32 / 255.0,
                    pixel[2] as f32 / 255.0,
                )
            })
            .collect();

        Ok(Texture {
            width,
            height,
            texels,
        })
    }

    // Return texture width
    pub fn width(&self) -> usize {
        self.width
    }

    // Return texture height
    pub fn height(&self) -> usize {
        self.height
    }

    // Fetch a texel using integer coordinates
    fn texel(&self, x: i32, y: i32) -> Vec3 {
        // Repeat horizontally around the sphere
        let x = x.rem_euclid(self.width as i32) as usize;
        // Clamp vertically at the poles
        let y = y.clamp(0, self.height as i32 - 1) as usize;
        self.texels[y * self.width + x]
    }

    // Nearest-neighbor sampling
    pub fn sample_nearest(&self, uv: Vec2) -> Vec3 {
        let x = (uv.x * self.width as f32).floor() as i32;

        let y = (uv.y.clamp(0.0, 1.0) * self.height as f32).floor() as i32;

        self.texel(x, y)
    }

    // Bilinear interpolation
    pub fn sample_bilinear(&self, uv: Vec2) -> Vec3 {
        // Convert UV coordinates to texel coordinates
        // Subtract 0.5 because texels are sampled
        // relative to their centers
        let x = uv.x * self.width as f32 - 0.5;

        let y = uv.y.clamp(0.0, 1.0) * self.height as f32 - 0.5;

        // Fractional distances
        let s = x - x.floor();
        let t = y - y.floor();

        // Integer texel coordinates
        let i = x.floor() as i32;
        let j = y.floor() as i32;

        // Fetch four neighboring texels
        let top_left = self.texel(i, j);
        let top_right = self.texel(i + 1, j);

        let bottom_left = self.texel(i, j + 1);
        let bottom_right = self.texel(i + 1, j + 1);

        // Interpolate horizontally
        let top = top_left.lerp(top_right, s);
        let bottom = bottom_left.lerp(bottom_right, s);

        // Interpolate vertically
        top.lerp(bottom, t)
    }

    // Default texture sampling method
    pub fn sample(&self, uv: Vec2) -> Vec3 {
        self.sample_bilinear(uv)
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    // Create a small texture for testing
    fn test_texture() -> Texture {
        Texture {
            width: 2,
            height: 2,
            texels: vec![
                // Top row
                Vec3::new(1.0, 0.0, 0.0), // Red
                Vec3::new(0.0, 1.0, 0.0), // Green
                // Bottom row
                Vec3::new(0.0, 0.0, 1.0), // Blue
                Vec3::new(1.0, 1.0, 1.0), // White
            ],
        }
    }

    // Test texture dimensions
    #[test]
    fn test_dimensions() {
        let texture = test_texture();

        assert_eq!(texture.width(), 2);
        assert_eq!(texture.height(), 2);
    }

    // Test nearest-neighbor sampling
    #[test]
    fn test_nearest_sampling() {
        let texture = test_texture();

        assert_eq!(
            texture.sample_nearest(Vec2::new(0.25, 0.25)),
            Vec3::new(1.0, 0.0, 0.0)
        );

        assert_eq!(
            texture.sample_nearest(Vec2::new(0.75, 0.25)),
            Vec3::new(0.0, 1.0, 0.0)
        );

        assert_eq!(
            texture.sample_nearest(Vec2::new(0.25, 0.75)),
            Vec3::new(0.0, 0.0, 1.0)
        );

        assert_eq!(texture.sample_nearest(Vec2::new(0.75, 0.75)), Vec3::ONE);
    }

    // Test bilinear interpolation at the center
    #[test]
    fn test_bilinear_center() {
        let texture = test_texture();

        let color = texture.sample_bilinear(Vec2::new(0.5, 0.5));

        // Average of red, green, blue, and white
        let expected = Vec3::splat(0.5);

        assert!((color - expected).length() < 1e-5);
    }

    // Test bilinear sampling at texel centers
    #[test]
    fn test_bilinear_texel_centers() {
        let texture = test_texture();

        assert_eq!(texture.sample_bilinear(Vec2::new(0.25, 0.25)), Vec3::X);

        assert_eq!(texture.sample_bilinear(Vec2::new(0.75, 0.25)), Vec3::Y);

        assert_eq!(texture.sample_bilinear(Vec2::new(0.25, 0.75)), Vec3::Z);

        assert_eq!(texture.sample_bilinear(Vec2::new(0.75, 0.75)), Vec3::ONE);
    }

    // Test horizontal repeat wrapping
    #[test]
    fn test_horizontal_wrapping() {
        let texture = test_texture();

        let a = texture.sample_nearest(Vec2::new(0.25, 0.25));

        let b = texture.sample_nearest(Vec2::new(1.25, 0.25));

        assert_eq!(a, b);
    }

    // Test vertical clamping
    #[test]
    fn test_vertical_clamping() {
        let texture = test_texture();

        let top = texture.sample_nearest(Vec2::new(0.25, -0.5));

        let bottom = texture.sample_nearest(Vec2::new(0.25, 1.5));

        assert_eq!(top, Vec3::X);
        assert_eq!(bottom, Vec3::Z);
    }

    // Test default sampling uses bilinear
    #[test]
    fn test_default_sampling() {
        let texture = test_texture();

        let uv = Vec2::new(0.5, 0.5);

        assert_eq!(texture.sample(uv), texture.sample_bilinear(uv));
    }

    // Test image loading
    #[test]
    fn test_load_image() {
        use image::{Rgb, RgbImage};

        let mut image = RgbImage::new(2, 2);

        image.put_pixel(0, 0, Rgb([255, 0, 0]));
        image.put_pixel(1, 0, Rgb([0, 255, 0]));
        image.put_pixel(0, 1, Rgb([0, 0, 255]));
        image.put_pixel(1, 1, Rgb([255, 255, 255]));

        let path = std::env::temp_dir().join(format!("texture_test_{}.png", std::process::id()));

        image.save(&path).unwrap();

        let texture = Texture::load(path.to_str().unwrap()).unwrap();

        assert_eq!(texture.width(), 2);
        assert_eq!(texture.height(), 2);

        assert_eq!(texture.sample_nearest(Vec2::new(0.25, 0.25)), Vec3::X);

        std::fs::remove_file(path).unwrap();
    }

    // Test bilinear interpolation across longitude seam
    #[test]
    fn test_bilinear_seam() {
        let texture = test_texture();

        let left = texture.sample_bilinear(Vec2::new(0.0, 0.25));

        let right = texture.sample_bilinear(Vec2::new(1.0, 0.25));

        assert!((left - right).length() < 1e-5);
    }
}
