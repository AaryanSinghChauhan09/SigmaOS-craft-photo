#![forbid(unsafe_code)]
//! Craft photo pixel buffer and non-destructive adjustment engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PhotoError {
    #[error("invalid image dimensions: {0}x{1}")]
    InvalidDimensions(u32, u32),
    #[error("crop rectangle out of bounds")]
    CropOutOfBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgba>,
}

impl ImageBuffer {
    pub fn filled(width: u32, height: u32, color: Rgba) -> Result<Self, PhotoError> {
        if width == 0 || height == 0 {
            return Err(PhotoError::InvalidDimensions(width, height));
        }
        Ok(Self {
            width,
            height,
            pixels: vec![color; (width as usize) * (height as usize)],
        })
    }

    pub fn adjust_brightness(&mut self, delta: i16) {
        for px in &mut self.pixels {
            px.r = (i16::from(px.r) + delta).clamp(0, 255) as u8;
            px.g = (i16::from(px.g) + delta).clamp(0, 255) as u8;
            px.b = (i16::from(px.b) + delta).clamp(0, 255) as u8;
        }
    }

    pub fn to_grayscale(&mut self) {
        for px in &mut self.pixels {
            let luma =
                ((u16::from(px.r) * 30 + u16::from(px.g) * 59 + u16::from(px.b) * 11) / 100) as u8;
            px.r = luma;
            px.g = luma;
            px.b = luma;
        }
    }

    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Result<Self, PhotoError> {
        if w == 0 || h == 0 || x + w > self.width || y + h > self.height {
            return Err(PhotoError::CropOutOfBounds);
        }
        let mut out = Vec::with_capacity((w as usize) * (h as usize));
        for row in y..(y + h) {
            let start = (row * self.width + x) as usize;
            let end = start + (w as usize);
            out.extend_from_slice(&self.pixels[start..end]);
        }
        Ok(Self {
            width: w,
            height: h,
            pixels: out,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_photo_brightness_grayscale_and_crop_aaa() {
        // Arrange
        let mut img = ImageBuffer::filled(
            4,
            4,
            Rgba {
                r: 100,
                g: 150,
                b: 200,
                a: 255,
            },
        )
        .unwrap();

        // Act
        img.adjust_brightness(20);
        img.to_grayscale();
        let cropped = img.crop(1, 1, 2, 2).unwrap();

        // Assert
        assert_eq!(cropped.pixels.len(), 4);
        assert_eq!(cropped.pixels[0].r, cropped.pixels[0].g);
    }

    #[test]
    fn test_invalid_dimensions_and_crop_fail_fast_aaa() {
        // Arrange & Act
        let bad = ImageBuffer::filled(
            0,
            4,
            Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            },
        );
        let ok = ImageBuffer::filled(
            2,
            2,
            Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            },
        )
        .unwrap();

        // Assert
        assert!(matches!(bad, Err(PhotoError::InvalidDimensions(0, 4))));
        assert!(matches!(
            ok.crop(1, 1, 5, 5),
            Err(PhotoError::CropOutOfBounds)
        ));
    }
}
