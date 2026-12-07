use glam::Vec3;
use image::{Rgb, RgbImage};

// Film stores the rendered image
pub struct Film {
    width: u32,
    height: u32,
    pixels: Vec<Vec3>,
}

impl Film {
    // Constructor
    pub fn new(width: u32, height: u32) -> Film {
        Film {
            width,
            height,
            pixels: vec![Vec3::ZERO; (width as usize) * (height as usize)],
        }
    }

    // Return image width
    pub fn width(&self) -> u32 {
        self.width
    }

    // Return image height
    pub fn height(&self) -> u32 {
        self.height
    }

    // Return aspect ratio
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    // Set the color of one pixel
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Vec3) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = (y * self.width + x) as usize;

        self.pixels[index] = color;
    }

    // Get the color of one pixel
    pub fn get_pixel(&self, x: u32, y: u32) -> Vec3 {
        let index = (y * self.width + x) as usize;

        self.pixels[index]
    }

    // Save the image as a PNG
    pub fn save(&self, filename: &str) {
        let mut image = RgbImage::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y).clamp(Vec3::ZERO, Vec3::ONE);

                let r = (color.x * 255.0).round() as u8;
                let g = (color.y * 255.0).round() as u8;
                let b = (color.z * 255.0).round() as u8;

                image.put_pixel(x, y, Rgb([r, g, b]));
            }
        }

        image.save(filename).expect("Failed to save PNG image");
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    // Test film dimensions
    #[test]
    fn test_film_dimensions() {
        let film = Film::new(1024, 768);

        assert_eq!(film.width(), 1024);
        assert_eq!(film.height(), 768);
    }

    // Test aspect ratio
    #[test]
    fn test_aspect_ratio() {
        let film = Film::new(1024, 768);

        let expected = 1024.0 / 768.0;

        assert!((film.aspect() - expected).abs() < 1e-6);
    }

    // Test setting and getting a pixel
    #[test]
    fn test_set_get_pixel() {
        let mut film = Film::new(4, 4);

        let color = Vec3::new(0.8, 0.3, 0.2);

        film.set_pixel(2, 1, color);

        assert_eq!(film.get_pixel(2, 1), color);
    }

    // Test default pixel color
    #[test]
    fn test_default_pixel() {
        let film = Film::new(4, 4);

        assert_eq!(film.get_pixel(0, 0), Vec3::ZERO);
    }

    // Test out-of-bounds writes
    #[test]
    fn test_out_of_bounds_write() {
        let mut film = Film::new(2, 2);

        film.set_pixel(5, 5, Vec3::ONE);

        assert_eq!(film.get_pixel(0, 0), Vec3::ZERO);
    }

    // Test saving a PNG file
    #[test]
    fn test_save_png() {
        let mut film = Film::new(2, 2);

        film.set_pixel(0, 0, Vec3::new(1.0, 0.0, 0.0));
        film.set_pixel(1, 0, Vec3::new(0.0, 1.0, 0.0));
        film.set_pixel(0, 1, Vec3::new(0.0, 0.0, 1.0));
        film.set_pixel(1, 1, Vec3::ONE);

        let path = std::env::temp_dir().join(format!("film_test_{}.png", std::process::id()));

        film.save(path.to_str().unwrap());

        assert!(path.exists());

        let loaded = image::open(&path).unwrap().to_rgb8();

        assert_eq!(loaded.dimensions(), (2, 2));
        assert_eq!(loaded.get_pixel(0, 0).0, [255, 0, 0]);
        assert_eq!(loaded.get_pixel(1, 0).0, [0, 255, 0]);

        std::fs::remove_file(path).unwrap();
    }
}
