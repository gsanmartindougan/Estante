use super::*;

pub(super) fn background_viewport_size(size: (u32, u32), scale_factor: f32) -> (u32, u32) {
    let scale = scale_factor.max(0.1);
    (
        (size.0.max(1) as f32 * scale).round().max(1.0) as u32,
        (size.1.max(1) as f32 * scale).round().max(1.0) as u32,
    )
}

pub(super) fn background_sizes(viewport: (u32, u32)) -> ((u32, u32), (u32, u32)) {
    let (width, height) = (viewport.0.max(1), viewport.1.max(1));
    let scale = (2560.0 / width as f32).min(1440.0 / height as f32).min(1.0);
    (
        (
            (width as f32 * scale).round().max(1.0) as u32,
            (height as f32 * scale).round().max(1.0) as u32,
        ),
        (width.min(2560), height.min(1440)),
    )
}

pub(super) fn background_pixels(
    game: &Game,
    split: &str,
    blur: i32,
    position: &str,
    size: (u32, u32),
    global: Option<String>,
    fill_mode: String,
    fallback_color: [u8; 3],
) -> Option<image::RgbaImage> {
    let Some(primary_path) = global.as_deref().or_else(|| game.field("banner")) else {
        return None;
    };
    let (size, decode_size) = background_sizes(size);
    let primary_path = clean_image_path(primary_path);
    let secondary_path = if global.is_some() {
        None
    } else {
        game.field("banner_secondary")
            .or_else(|| game.field("secondary"))
            .map(clean_image_path)
    };
    let sample_dominant = fill_mode == "dominant"
        && position != "full"
        && (split == "single" || secondary_path.is_none());
    let mut dominant_sample = None;
    let paired_pixels = secondary_path.and_then(|secondary| {
        (split != "single").then(|| {
            compose_slint_background_pair(
                primary_path,
                secondary,
                split,
                position,
                &fill_mode,
                blur,
                fallback_color,
                size,
            )
        })?
    });
    let paired = paired_pixels.is_some();
    let mut pixels = paired_pixels.or_else(|| {
        load_background_pixels(
            primary_path,
            sample_dominant,
            &mut dominant_sample,
            decode_size,
        )
    });
    let Some(mut pixels) = pixels.take() else {
        return None;
    };
    if blur > 0 && !paired {
        pixels = blur_background_image(&pixels, blur);
    }
    if split == "single" || secondary_path.is_none() {
        pixels = positioned_background(
            &pixels,
            position,
            size,
            &fill_mode,
            if position == "full" { 0 } else { blur },
            dominant_sample.as_ref(),
        );
    }
    Some(pixels)
}

pub(super) fn blur_background_image(pixels: &image::RgbaImage, radius: i32) -> image::RgbaImage {
    let radius = radius.clamp(0, 40);
    if radius == 0 {
        return pixels.clone();
    }
    let amount = radius as f32 / 40.0;
    let lod = (amount * 40.0 / 64.0).sqrt() * 1.2 - 0.2;
    let centers = [0.1_f32, 0.3, 0.5, 0.7, 0.9, 1.1];
    let mut weights = centers.map(|center| (1.0 - (lod - center).abs() * 2.0).clamp(0.0, 1.0));
    let weight_sum: f32 = weights.iter().sum();
    weights.iter_mut().for_each(|weight| *weight /= weight_sum);

    // Qt MultiEffect builds five half-size blur layers, then mixes all six levels.
    let first_size = |size: u32| ((size as f32 / 16.0).ceil() * 8.0) as u32;
    let mut levels = vec![pixels.clone()];
    for layer in 0..5 {
        let source = levels.last().unwrap();
        let (width, height) = if layer == 0 {
            (first_size(pixels.width()), first_size(pixels.height()))
        } else {
            (source.width().div_ceil(2), source.height().div_ceil(2))
        };
        let offset = (1.0 / width as f32, 1.0 / height as f32);
        levels.push(image::RgbaImage::from_fn(width, height, |x, y| {
            let u = (x as f32 + 0.5) / width as f32;
            let v = (y as f32 + 0.5) / height as f32;
            let samples = [
                (u + offset.0, v + offset.1 * 0.33),
                (u + offset.0 * 0.33, v - offset.1),
                (u - offset.0 * 0.33, v + offset.1),
                (u - offset.0, v - offset.1 * 0.33),
            ];
            let mut color = [0.0_f32; 4];
            for (sample_u, sample_v) in samples {
                let sample = sample_rgba_texture(source, sample_u, sample_v);
                for channel in 0..4 {
                    color[channel] += sample[channel] * 0.25;
                }
            }
            image::Rgba(color.map(|channel| channel.round().clamp(0.0, 255.0) as u8))
        }));
    }

    image::RgbaImage::from_fn(pixels.width(), pixels.height(), |x, y| {
        let u = (x as f32 + 0.5) / pixels.width() as f32;
        let v = (y as f32 + 0.5) / pixels.height() as f32;
        let mut color = [0.0_f32; 4];
        for (level, weight) in levels.iter().zip(weights) {
            let sample = sample_rgba_texture(level, u, v);
            for channel in 0..4 {
                color[channel] += sample[channel] * weight;
            }
        }
        image::Rgba(color.map(|channel| channel.round().clamp(0.0, 255.0) as u8))
    })
}

pub(super) fn sample_rgba_texture(pixels: &image::RgbaImage, u: f32, v: f32) -> [f32; 4] {
    let x = (u * pixels.width() as f32 - 0.5).clamp(0.0, pixels.width().saturating_sub(1) as f32);
    let y = (v * pixels.height() as f32 - 0.5).clamp(0.0, pixels.height().saturating_sub(1) as f32);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(pixels.width() - 1);
    let y1 = (y0 + 1).min(pixels.height() - 1);
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let top_left = pixels.get_pixel(x0, y0).0;
    let top_right = pixels.get_pixel(x1, y0).0;
    let bottom_left = pixels.get_pixel(x0, y1).0;
    let bottom_right = pixels.get_pixel(x1, y1).0;
    let mut color = [0.0; 4];
    for channel in 0..4 {
        let top = top_left[channel] as f32 * (1.0 - tx) + top_right[channel] as f32 * tx;
        let bottom = bottom_left[channel] as f32 * (1.0 - tx) + bottom_right[channel] as f32 * tx;
        color[channel] = top * (1.0 - ty) + bottom * ty;
    }
    color
}

pub(super) fn compose_slint_background_pair(
    primary_path: &str,
    secondary_path: &str,
    split: &str,
    position: &str,
    fill_mode: &str,
    blur: i32,
    fallback_color: [u8; 3],
    size: (u32, u32),
) -> Option<image::RgbaImage> {
    let primary_source = decode_image(std::path::Path::new(primary_path)).ok();
    let secondary_source = decode_image(std::path::Path::new(secondary_path)).ok();
    if primary_source.is_none() && secondary_source.is_none() {
        return None;
    }
    let split = match split {
        "horizontal" | "vertical" | "diagonal" => split,
        _ => "diagonal",
    };
    let (width, height) = (size.0.max(1), size.1.max(1));
    let band = (width.min(height) as f32 * 0.12).min(128.0).max(1.0);
    let (region_width, region_height) = match split {
        "vertical" => ((width as f32 / 2.0 + band / 2.0).round() as u32, height),
        "horizontal" => (width, (height as f32 / 2.0 + band / 2.0).round() as u32),
        _ => (width, height),
    };
    let secondary_offset = match split {
        "vertical" => width.saturating_sub(region_width),
        "horizontal" => height.saturating_sub(region_height),
        _ => 0,
    };
    let make_region = |source: Option<&image::DynamicImage>| {
        let Some(source) = source else {
            let fallback = image::RgbaImage::from_pixel(
                region_width,
                region_height,
                image::Rgba([fallback_color[0], fallback_color[1], fallback_color[2], 255]),
            );
            return (fallback.clone(), fallback);
        };
        let hero = if position == "full" {
            let blurred_source = blur_background_image(&source.to_rgba8(), blur);
            positioned_background(
                &blurred_source,
                position,
                (region_width, region_height),
                fill_mode,
                0,
                None,
            )
        } else {
            blur_background_image(
                &resize_background_crop(source, region_width, region_height, position),
                blur,
            )
        };
        let fill = background_fill_region(
            source,
            region_width,
            region_height,
            position,
            fill_mode,
            blur,
            fallback_color,
        );
        (hero, fill)
    };
    let (primary, primary_fill) = make_region(primary_source.as_ref());
    let (secondary, secondary_fill) = make_region(secondary_source.as_ref());
    if primary_source.is_none() {
        let secondary_composited = composite_background_region(&secondary, &secondary_fill);
        return Some(image::RgbaImage::from_fn(width, height, |x, y| {
            let (inside, source_x, source_y) = match split {
                "vertical" => (
                    x >= secondary_offset,
                    x.saturating_sub(secondary_offset).min(region_width - 1),
                    y.min(region_height - 1),
                ),
                "horizontal" => (
                    y >= secondary_offset,
                    x.min(region_width - 1),
                    y.saturating_sub(secondary_offset).min(region_height - 1),
                ),
                _ => (true, x, y),
            };
            if inside {
                *secondary_composited.get_pixel(source_x, source_y)
            } else {
                image::Rgba([fallback_color[0], fallback_color[1], fallback_color[2], 255])
            }
        }));
    }
    let normalizer = ((1.0 / width as f32).powi(2) + (1.0 / height as f32).powi(2)).sqrt();
    let over = |background: [u8; 4], foreground: [u8; 4], coverage: f32| {
        let alpha = foreground[3] as f32 / 255.0 * coverage;
        let inverse = 1.0 - alpha;
        [
            (foreground[0] as f32 * alpha + background[0] as f32 * inverse).round() as u8,
            (foreground[1] as f32 * alpha + background[1] as f32 * inverse).round() as u8,
            (foreground[2] as f32 * alpha + background[2] as f32 * inverse).round() as u8,
            255,
        ]
    };

    Some(image::RgbaImage::from_fn(width, height, |x, y| {
        let (
            primary_x,
            primary_y,
            secondary_x,
            secondary_y,
            primary_inside,
            secondary_inside,
            distance,
        ) = match split {
            "horizontal" => (
                x.min(region_width - 1),
                y.min(region_height - 1),
                x.min(region_width - 1),
                y.saturating_sub(secondary_offset).min(region_height - 1),
                y < region_height,
                y >= secondary_offset,
                y as f32 - height as f32 / 2.0,
            ),
            "vertical" => (
                x.min(region_width - 1),
                y.min(region_height - 1),
                x.saturating_sub(secondary_offset).min(region_width - 1),
                y.min(region_height - 1),
                x < region_width,
                x >= secondary_offset,
                x as f32 - width as f32 / 2.0,
            ),
            "diagonal" => (
                x,
                y,
                x,
                y,
                true,
                true,
                (x as f32 / width as f32 + y as f32 / height as f32 - 1.0) / normalizer,
            ),
            _ => (x, y, x, y, true, false, -band),
        };
        let linear_mask = (0.5 - distance / band).clamp(0.0, 1.0);
        // Qt MultiEffect uses thresholdMin 0.5 and spreadAtMin 0.5 here.
        let smooth_mask = ((linear_mask - 0.25) / 0.5).clamp(0.0, 1.0);
        let mix = smooth_mask * smooth_mask * (3.0 - 2.0 * smooth_mask);
        let mut pixel = [fallback_color[0], fallback_color[1], fallback_color[2], 255];
        if position != "full" {
            if secondary_inside {
                pixel = over(
                    pixel,
                    secondary_fill.get_pixel(secondary_x, secondary_y).0,
                    1.0,
                );
            }
            if primary_inside {
                pixel = over(pixel, primary_fill.get_pixel(primary_x, primary_y).0, mix);
            }
        }
        if secondary_inside {
            pixel = over(pixel, secondary.get_pixel(secondary_x, secondary_y).0, 1.0);
        }
        if primary_inside {
            pixel = over(pixel, primary.get_pixel(primary_x, primary_y).0, mix);
        }
        image::Rgba(pixel)
    }))
}

pub(super) fn resize_background_crop(
    source: &image::DynamicImage,
    width: u32,
    height: u32,
    position: &str,
) -> image::RgbaImage {
    use image::imageops::FilterType;
    let (source_width, source_height) = (source.width(), source.height());
    let target_ratio = width as f64 / height as f64;
    let source_ratio = source_width as f64 / source_height as f64;
    let (x, y, crop_width, crop_height) = if source_ratio > target_ratio {
        let crop_width = (source_height as f64 * target_ratio)
            .round()
            .clamp(1.0, source_width as f64) as u32;
        (
            (source_width - crop_width) / 2,
            0,
            crop_width,
            source_height,
        )
    } else {
        let crop_height = (source_width as f64 / target_ratio)
            .round()
            .clamp(1.0, source_height as f64) as u32;
        let overflow_y = source_height - crop_height;
        let y = match position {
            "top" => 0,
            "lower" => overflow_y,
            _ => overflow_y / 2,
        };
        (0, y, source_width, crop_height)
    };
    source
        .crop_imm(x, y, crop_width, crop_height)
        .resize_exact(width, height, FilterType::Lanczos3)
        .into_rgba8()
}

pub(super) fn background_fill_region(
    source: &image::DynamicImage,
    width: u32,
    height: u32,
    position: &str,
    fill_mode: &str,
    blur: i32,
    fallback_color: [u8; 3],
) -> image::RgbaImage {
    if position == "full" {
        return image::RgbaImage::from_pixel(
            width,
            height,
            image::Rgba([fallback_color[0], fallback_color[1], fallback_color[2], 255]),
        );
    }
    if fill_mode == "dominant" {
        let sample = source.thumbnail(64, 64).into_rgba8();
        let color = dominant_color(&sample);
        return image::RgbaImage::from_pixel(
            width,
            height,
            image::Rgba([color[0], color[1], color[2], 255]),
        );
    }

    let expanded_width = width.saturating_add(96);
    let expanded_height = height.saturating_add(96);
    let expanded = resize_background_crop(source, expanded_width, expanded_height, position);
    let blurred = blur_background_image(&expanded, blur);
    image::imageops::crop_imm(&blurred, 48, 48, width, height).to_image()
}

pub(super) fn composite_background_region(
    hero: &image::RgbaImage,
    fill: &image::RgbaImage,
) -> image::RgbaImage {
    image::RgbaImage::from_fn(hero.width(), hero.height(), |x, y| {
        let foreground = hero.get_pixel(x, y).0;
        let background = fill.get_pixel(x, y).0;
        let alpha = foreground[3] as f32 / 255.0;
        image::Rgba([
            (foreground[0] as f32 * alpha + background[0] as f32 * (1.0 - alpha)).round() as u8,
            (foreground[1] as f32 * alpha + background[1] as f32 * (1.0 - alpha)).round() as u8,
            (foreground[2] as f32 * alpha + background[2] as f32 * (1.0 - alpha)).round() as u8,
            255,
        ])
    })
}

pub(super) fn load_background_pixels(
    path: &str,
    sample_dominant: bool,
    dominant_sample: &mut Option<image::RgbaImage>,
    size: (u32, u32),
) -> Option<image::RgbaImage> {
    let source = decode_image(std::path::Path::new(path)).ok()?;
    if sample_dominant {
        *dominant_sample = Some(source.thumbnail(64, 64).into_rgba8());
    }
    Some(source.thumbnail(size.0.max(1), size.1.max(1)).into_rgba8())
}

pub(super) fn positioned_background(
    pixels: &image::RgbaImage,
    position: &str,
    size: (u32, u32),
    fill_mode: &str,
    blur: i32,
    dominant_sample: Option<&image::RgbaImage>,
) -> image::RgbaImage {
    use image::imageops::{FilterType, overlay};
    let (width, height) = size;
    let source = image::DynamicImage::ImageRgba8(pixels.clone());
    let mut filler = if fill_mode == "dominant" {
        let sample = dominant_sample
            .cloned()
            .unwrap_or_else(|| source.thumbnail(64, 64).into_rgba8());
        let color = dominant_color(&sample);
        image::RgbaImage::from_pixel(
            width,
            height,
            image::Rgba([color[0], color[1], color[2], 255]),
        )
    } else {
        let fill = source
            .resize_to_fill(width, height, FilterType::Triangle)
            .into_rgba8();
        blur_background_image(&fill, blur)
    };
    let mut hero = source
        .resize(width, height, FilterType::Lanczos3)
        .into_rgba8();
    let hero_width = hero.width();
    let hero_height = hero.height();
    let feather = ((width.min(height) as f32 * 0.08).clamp(24.0, 96.0))
        .min(hero_width.min(hero_height) as f32 / 2.0)
        .max(1.0);
    for (x, y, pixel) in hero.enumerate_pixels_mut() {
        let alpha = if position == "full" {
            let edge = x.min(hero_width - 1 - x).min(y.min(hero_height - 1 - y)) as f32;
            let progress = (edge / feather).clamp(0.0, 1.0);
            progress * progress * (3.0 - 2.0 * progress)
        } else {
            let progress = y as f32 / hero_height.max(1) as f32;
            let progress = if position == "lower" {
                1. - progress
            } else {
                progress
            };
            let stops = [(0., 1.), (0.45, 1.), (0.65, 0.85), (0.82, 0.35), (1., 0.)];
            stops
                .windows(2)
                .find(|pair| progress <= pair[1].0)
                .map(|pair| {
                    let t = (progress - pair[0].0) / (pair[1].0 - pair[0].0);
                    pair[0].1 + t * (pair[1].1 - pair[0].1)
                })
                .unwrap_or(0.)
        };
        pixel.0[3] = (pixel.0[3] as f32 * alpha) as u8;
    }
    overlay(
        &mut filler,
        &hero,
        i64::from((width - hero.width()) / 2),
        if position == "lower" {
            i64::from(height - hero.height())
        } else if position == "full" {
            i64::from((height - hero.height()) / 2)
        } else {
            0
        },
    );
    filler
}

pub(super) fn dominant_color(sample: &image::RgbaImage) -> [u8; 3] {
    let mut histogram = [[0u32; 5]; 8 * 8 * 8];
    for (position, pixel) in sample.pixels().enumerate() {
        if pixel[3] < 128 {
            continue;
        }
        let bin = (usize::from(pixel[0] / 32) << 6)
            | (usize::from(pixel[1] / 32) << 3)
            | usize::from(pixel[2] / 32);
        let bucket = &mut histogram[bin];
        if bucket[0] == 0 {
            bucket[4] = position as u32 + 1;
        }
        bucket[0] += 1;
        bucket[1] += u32::from(pixel[0]);
        bucket[2] += u32::from(pixel[1]);
        bucket[3] += u32::from(pixel[2]);
    }

    let mut dominant = None;
    for (bin, bucket) in histogram.iter().enumerate() {
        if bucket[0] == 0 {
            continue;
        }
        if dominant.is_none_or(|(_, current): (usize, &[u32; 5])| {
            bucket[0] > current[0] || (bucket[0] == current[0] && bucket[4] < current[4])
        }) {
            dominant = Some((bin, bucket));
        }
    }
    let Some((_, bucket)) = dominant else {
        return [32, 32, 32];
    };
    [
        rounded_average(bucket[1], bucket[0]),
        rounded_average(bucket[2], bucket[0]),
        rounded_average(bucket[3], bucket[0]),
    ]
}

pub(super) fn rounded_average(sum: u32, count: u32) -> u8 {
    let quotient = sum / count;
    let remainder = sum % count;
    let round_up = remainder * 2 > count || (remainder * 2 == count && quotient % 2 == 1);
    (quotient + u32::from(round_up)) as u8
}

pub(super) fn clean_image_path(path: &str) -> &str {
    path.strip_prefix("file://").unwrap_or(path)
}

pub(super) fn parse_color(value: &str) -> slint::Color {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if valid_color(value) {
        if let Ok(argb) = u32::from_str_radix(hex, 16) {
            return slint::Color::from_argb_encoded(if hex.len() == 6 {
                argb | 0xff000000
            } else {
                argb
            });
        }
    }
    slint::Color::from_rgb_u8(255, 255, 255)
}
