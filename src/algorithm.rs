//! OpenCV PHash compares the lowest 8×8 orthonormal DCT coefficients
//! with their mean, including the zeroed DC term in both steps.

use perceptual_core::pixels::{cv_gray, pack_le};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    const SIZE: usize = 32;
    let gray = cv_gray(image, SIZE, SIZE);
    let mut coefficients = crate::dct::low(&gray);
    coefficients[0] = 0.;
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

#[test]
fn matches_ipp_for_antisymmetric_stripes() {
    for (step, expected) in [
        (3, "01ffffffffffffff"),
        (5, "81fffffffffffffe"),
        (7, "e1fffffffffefefe"),
        (8, "f5fffffffffefffe"),
        (11, "59fffffefefffeff"),
    ] {
        let pixels: [[u8; 3]; 1024] = std::array::from_fn(|i| {
            let x = i % 32 / step % 2;
            let y = i / 32 / step % 2;
            [((1 + x - y) * 127) as u8; 3]
        });
        let image = crate::Rgb {
            width: 32,
            height: 32,
            pixels: pixels.as_flattened(),
        };
        assert_eq!(hash(&image), [expected]);
    }
}
