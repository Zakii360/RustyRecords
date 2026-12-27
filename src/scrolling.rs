use image::{RgbaImage, imageops};

/// Joins two vertically adjacent screenshots using the strongest matching overlap.
/// The images must have the same width. Returns None when no convincing overlap exists.
pub fn stitch_vertical(top: &RgbaImage, bottom: &RgbaImage) -> Option<RgbaImage> {
    if top.width() != bottom.width() || top.width() < 8 {
        return None;
    }

    let maximum_overlap = top.height().min(bottom.height()).min(1600);
    let minimum_overlap = 16.min(maximum_overlap);
    if maximum_overlap < minimum_overlap {
        return None;
    }

    let mut best_overlap = 0;
    let mut best_error = f64::MAX;

    for overlap in (minimum_overlap..=maximum_overlap).step_by(2) {
        let mut error = 0u64;
        let mut samples = 0u64;
        let step_x = (top.width() / 128).max(1);
        let step_y = (overlap / 64).max(1);

        for y in (0..overlap).step_by(step_y as usize) {
            let top_y = top.height() - overlap + y;
            for x in (0..top.width()).step_by(step_x as usize) {
                let a = top.get_pixel(x, top_y).0;
                let b = bottom.get_pixel(x, y).0;
                let difference = i32::from(a[0]) - i32::from(b[0])
                    + i32::from(a[1]) - i32::from(b[1])
                    + i32::from(a[2]) - i32::from(b[2]);
                error += difference.unsigned_abs() as u64;
                samples += 3;
            }
        }

        let mean_error = error as f64 / samples.max(1) as f64;
        if mean_error < best_error {
            best_error = mean_error;
            best_overlap = overlap;
        }
    }

    if best_overlap == 0 || best_error > 22.0 {
        return None;
    }

    let remaining_height = bottom.height().saturating_sub(best_overlap);
    let mut output = RgbaImage::new(top.width(), top.height() + remaining_height);
    imageops::replace(&mut output, top, 0, 0);

    let new_part = imageops::crop_imm(
        bottom,
        0,
        best_overlap,
        bottom.width(),
        remaining_height,
    )
    .to_image();
    imageops::replace(&mut output, &new_part, 0, top.height() as i64);

    Some(output)
}

#[cfg(test)]
mod tests {
    use super::stitch_vertical;
    use image::{Rgba, RgbaImage};

    #[test]
    fn identical_screenshots_have_a_matching_overlap() {
        let mut top = RgbaImage::new(32, 64);
        let mut bottom = RgbaImage::new(32, 64);

        for y in 0..64 {
            for x in 0..32 {
                let pixel = Rgba([x as u8, y as u8, (x + y) as u8, 255]);
                top.put_pixel(x, y, pixel);
                bottom.put_pixel(x, y, pixel);
            }
        }

        let stitched = stitch_vertical(&top, &bottom).unwrap();
        assert!(stitched.height() <= 64);
    }
}
