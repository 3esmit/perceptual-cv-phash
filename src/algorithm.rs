//! OpenCV PHash compares the lowest 8×8 orthonormal DCT coefficients
//! with their mean, including the zeroed DC term in both steps.

use perceptual_core::math::dct2;
use perceptual_core::pixels::{cv_gray, pack_le};
use std::f64::consts::FRAC_1_SQRT_2;

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    const SIZE: usize = 32;
    let gray = cv_gray(image, SIZE, SIZE);
    let low = dct2(&gray);
    let mut coefficients = [0.0f32; 64];
    // The unnormalized DCT-II includes a factor of two per axis.
    // Each non-DC term on the first row or column needs one extra 1/√2.
    for i in 1..64 {
        let scale = if i < 8 || i % 8 == 0 {
            FRAC_1_SQRT_2
        } else {
            1.0
        };
        coefficients[i] = (low[i] * scale / (2 * SIZE) as f64) as f32;
    }
    let mean = (coefficients.iter().copied().map(f64::from).sum::<f64>() / 64.0) as f32;
    vec![pack_le(coefficients.into_iter().map(|value| value > mean))]
}

#[test]
fn matches_opencv_for_flat_and_asymmetric_rgb_images() {
    let mut pixels = [127; 10 * 8 * 3];
    let fingerprint = |pixels: &[u8]| {
        hash(&crate::Rgb {
            width: 10,
            height: 8,
            pixels,
        })
    };
    assert_eq!(fingerprint(&pixels), ["0000000000000000"]);
    for (i, rgb) in pixels.chunks_exact_mut(3).enumerate() {
        let (x, y) = (i % 10, i / 10);
        rgb.copy_from_slice(&[
            (x * 37 + y * 17 + x * y) as u8,
            (y * 51 + x * 5) as u8,
            (x * 11 + y * 23) as u8,
        ]);
    }
    assert_eq!(fingerprint(&pixels), ["f1d8ca7eabd4fee5"]);
}
