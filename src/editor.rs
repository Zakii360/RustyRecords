use crate::geometry::RectI;
use eframe::egui::{Pos2, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditTool {
    Pen,
    Blur,
    Pixelate,
    Crop,
}

pub fn canvas_to_image(point: Pos2, canvas: Rect, width: u32, height: u32) -> (i32, i32) {
    let x = ((point.x - canvas.left()) / canvas.width().max(1.0) * width as f32)
        .round()
        .clamp(0.0, width.saturating_sub(1) as f32) as i32;
    let y = ((point.y - canvas.top()) / canvas.height().max(1.0) * height as f32)
        .round()
        .clamp(0.0, height.saturating_sub(1) as f32) as i32;
    (x, y)
}

pub fn draw_line(
    image: &mut image::RgbaImage,
    from: (i32, i32),
    to: (i32, i32),
    color: [u8; 4],
    thickness: u32,
) {
    let mut x0 = from.0;
    let mut y0 = from.1;
    let x1 = to.0;
    let y1 = to.1;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;
    let radius = (thickness.max(1) / 2) as i32;

    loop {
        for offset_y in -radius..=radius {
            for offset_x in -radius..=radius {
                let px = x0 + offset_x;
                let py = y0 + offset_y;
                if px >= 0 && py >= 0 && px < image.width() as i32 && py < image.height() as i32 {
                    image.put_pixel(px as u32, py as u32, image::Rgba(color));
                }
            }
        }

        if x0 == x1 && y0 == y1 {
            break;
        }

        let twice_error = 2 * error;
        if twice_error >= dy {
            error += dy;
            x0 += sx;
        }
        if twice_error <= dx {
            error += dx;
            y0 += sy;
        }
    }
}

pub fn blur_region(image: &mut image::RgbaImage, region: RectI, sigma: f32) {
    if !valid_region(image, region) {
        return;
    }

    let crop = image::imageops::crop_imm(
        image,
        region.left as u32,
        region.top as u32,
        region.width(),
        region.height(),
    )
    .to_image();
    let blurred = image::imageops::blur(&crop, sigma.max(1.0));
    image::imageops::replace(image, &blurred, region.left as i64, region.top as i64);
}

pub fn pixelate_region(image: &mut image::RgbaImage, region: RectI, block_size: u32) {
    if !valid_region(image, region) {
        return;
    }

    let crop = image::imageops::crop_imm(
        image,
        region.left as u32,
        region.top as u32,
        region.width(),
        region.height(),
    )
    .to_image();
    let small_width = (crop.width() / block_size.max(2)).max(1);
    let small_height = (crop.height() / block_size.max(2)).max(1);
    let small = image::imageops::resize(
        &crop,
        small_width,
        small_height,
        image::imageops::FilterType::Nearest,
    );
    let enlarged = image::imageops::resize(
        &small,
        crop.width(),
        crop.height(),
        image::imageops::FilterType::Nearest,
    );
    image::imageops::replace(image, &enlarged, region.left as i64, region.top as i64);
}

pub fn crop_to_region(image: &mut image::RgbaImage, region: RectI) {
    if !valid_region(image, region) {
        return;
    }

    *image = image::imageops::crop_imm(
        image,
        region.left as u32,
        region.top as u32,
        region.width(),
        region.height(),
    )
    .to_image();
}

fn valid_region(image: &image::RgbaImage, region: RectI) -> bool {
    region.is_valid()
        && region.left >= 0
        && region.top >= 0
        && region.right <= image.width() as i32
        && region.bottom <= image.height() as i32
}

#[cfg(test)]
mod tests {
    use super::{crop_to_region, draw_line, pixelate_region};
    use crate::geometry::RectI;
    use image::{Rgba, RgbaImage};

    #[test]
    fn line_drawing_changes_the_requested_pixels() {
        let mut image = RgbaImage::new(12, 12);
        draw_line(&mut image, (1, 1), (10, 10), [255, 0, 0, 255], 1);
        assert_eq!(image.get_pixel(5, 5), &Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn crop_includes_the_last_selected_row_and_column() {
        let mut image = RgbaImage::from_fn(4, 4, |x, y| {
            Rgba([x as u8, y as u8, 0, 255])
        });

        crop_to_region(
            &mut image,
            RectI {
                left: 1,
                top: 1,
                right: 3,
                bottom: 3,
            },
        );

        assert_eq!(image.dimensions(), (2, 2));
        assert_eq!(image.get_pixel(1, 1), &Rgba([2, 2, 0, 255]));
    }

    #[test]
    fn pixelation_changes_only_the_requested_region() {
        let mut image = RgbaImage::from_pixel(20, 20, Rgba([0, 0, 0, 255]));
        for y in 4..16 {
            for x in 4..16 {
                image.put_pixel(x, y, Rgba([x as u8 * 10, y as u8 * 10, 0, 255]));
            }
        }

        pixelate_region(
            &mut image,
            RectI {
                left: 4,
                top: 4,
                right: 16,
                bottom: 16,
            },
            4,
        );

        assert_eq!(image.get_pixel(0, 0), &Rgba([0, 0, 0, 255]));
    }
}
