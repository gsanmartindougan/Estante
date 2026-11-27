use super::*;

pub(in crate::slint_ui) fn image(path: Option<&str>) -> Image {
    let Some(path) = path.map(clean_image_path) else {
        return Image::default();
    };
    let Ok(metadata) = std::fs::metadata(Path::new(&path)) else {
        return Image::default();
    };
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |time| time.as_nanos());
    let cache_key = format!("{path}\0{modified}\0{}", metadata.len());
    thread_local! {
        static CACHE: RefCell<std::collections::HashMap<String, Image>> = RefCell::new(std::collections::HashMap::new());
        static ORDER: RefCell<std::collections::VecDeque<String>> = RefCell::new(std::collections::VecDeque::new());
    }
    if let Some(image) = CACHE.with(|cache| cache.borrow().get(&cache_key).cloned()) {
        return image;
    }
    if let Ok(decoded) = decode_image(std::path::Path::new(path)) {
        let pixels = decoded.thumbnail(480, 720).into_rgba8();
        let image = Image::from_rgba8(
            slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                pixels.as_raw(),
                pixels.width(),
                pixels.height(),
            ),
        );
        cache_image(&cache_key, image.clone(), &CACHE, &ORDER);
        return image;
    }
    if let Ok(image) = Image::load_from_path(std::path::Path::new(path)) {
        cache_image(&cache_key, image.clone(), &CACHE, &ORDER);
        image
    } else {
        Image::default()
    }
}

pub(in crate::slint_ui) fn cache_image(
    path: &str,
    image: Image,
    cache: &'static std::thread::LocalKey<RefCell<std::collections::HashMap<String, Image>>>,
    order: &'static std::thread::LocalKey<RefCell<std::collections::VecDeque<String>>>,
) {
    cache.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= 256 {
            order.with(|order| {
                if let Some(oldest) = order.borrow_mut().pop_front() {
                    cache.remove(&oldest);
                }
            });
        }
        cache.insert(path.to_owned(), image);
    });
    order.with(|order| order.borrow_mut().push_back(path.to_owned()));
}

pub(in crate::slint_ui) fn decode_image(
    path: &std::path::Path,
) -> Result<image::DynamicImage, image::ImageError> {
    decode_raster_image(path).or_else(|raster_error| {
        rasterize_svg(path, ROW_IMAGE_MAX_WIDTH, ROW_IMAGE_MAX_HEIGHT)
            .map(image::DynamicImage::ImageRgba8)
            .ok_or(raster_error)
    })
}

pub(in crate::slint_ui) fn validate_image_file(
    path: &std::path::Path,
) -> Result<(), image::ImageError> {
    decode_raster_image(path)
        .map(|_| ())
        .or_else(|raster_error| rasterize_svg(path, 1, 1).map(|_| ()).ok_or(raster_error))
}

pub(in crate::slint_ui) fn decode_raster_image(
    path: &std::path::Path,
) -> Result<image::DynamicImage, image::ImageError> {
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("wbmp"))
    {
        return decode_wbmp(path);
    }
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("xbm"))
    {
        return decode_xbm(path);
    }
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("xpm"))
    {
        return decode_xpm(path);
    }
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("icns"))
    {
        return decode_icns(path);
    }
    let mut reader = image::ImageReader::open(path)?;
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("cur"))
    {
        reader.set_format(image::ImageFormat::Ico);
    } else {
        reader = reader.with_guessed_format()?;
    }
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut decoded = image::DynamicImage::from_decoder(decoder)?;
    decoded.apply_orientation(orientation);
    Ok(decoded)
}

pub(in crate::slint_ui) fn decode_scaled_jpeg(
    path: &std::path::Path,
    max_width: u32,
    max_height: u32,
) -> Option<image::DynamicImage> {
    use std::io::{Read, Seek, SeekFrom};

    let mut file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut signature = [0; 2];
    file.read_exact(&mut signature).ok()?;
    if signature != [0xff, 0xd8] {
        return None;
    }
    file.seek(SeekFrom::Start(0)).ok()?;

    let mut decoder = jpeg_decoder::Decoder::new(file);
    decoder.read_info().ok()?;
    let info = decoder.info()?;
    if !matches!(
        info.pixel_format,
        jpeg_decoder::PixelFormat::L8 | jpeg_decoder::PixelFormat::RGB24
    ) {
        return None;
    }
    let orientation_reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let orientation = orientation_reader
        .into_decoder()
        .ok()?
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let swaps_axes = matches!(
        orientation,
        image::metadata::Orientation::Rotate90
            | image::metadata::Orientation::Rotate270
            | image::metadata::Orientation::Rotate90FlipH
            | image::metadata::Orientation::Rotate270FlipH
    );
    let (display_width, display_height) = if swaps_axes {
        (u32::from(info.height), u32::from(info.width))
    } else {
        (u32::from(info.width), u32::from(info.height))
    };
    if display_width <= max_width && display_height <= max_height {
        return None;
    }
    let (requested_width, requested_height) = if swaps_axes {
        (max_height, max_width)
    } else {
        (max_width, max_height)
    };
    let (width, height) = decoder
        .scale(
            u16::try_from(requested_width).ok()?,
            u16::try_from(requested_height).ok()?,
        )
        .ok()?;
    let pixels = decoder.decode().ok()?;
    let decoded = match decoder.info()?.pixel_format {
        jpeg_decoder::PixelFormat::L8 => {
            image::GrayImage::from_raw(u32::from(width), u32::from(height), pixels)
                .map(image::DynamicImage::ImageLuma8)
        }
        jpeg_decoder::PixelFormat::RGB24 => {
            image::RgbImage::from_raw(u32::from(width), u32::from(height), pixels)
                .map(image::DynamicImage::ImageRgb8)
        }
        _ => None,
    }?;
    let mut decoded = decoded;
    decoded.apply_orientation(orientation);
    Some(decoded)
}

pub(in crate::slint_ui) fn decode_scaled_png(
    path: &std::path::Path,
    max_width: u32,
    max_height: u32,
) -> Option<image::DynamicImage> {
    use std::io::BufReader;

    let file = std::fs::File::open(path).ok()?;
    let mut signature = [0; 8];
    std::io::Read::read_exact(&mut BufReader::new(file), &mut signature).ok()?;
    if signature != [137, 80, 78, 71, 13, 10, 26, 10] {
        return None;
    }

    let mut decoder = png::Decoder::new(BufReader::new(std::fs::File::open(path).ok()?));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().ok()?;
    let (source_width, source_height, interlaced) = {
        let info = reader.info();
        (info.width, info.height, info.interlaced)
    };
    let (color_type, bit_depth) = reader.output_color_type();
    if !matches!(bit_depth, png::BitDepth::Eight | png::BitDepth::Sixteen) {
        return None;
    }
    if !matches!(
        color_type,
        png::ColorType::Grayscale
            | png::ColorType::GrayscaleAlpha
            | png::ColorType::Rgb
            | png::ColorType::Rgba
    ) {
        return None;
    }

    let orientation = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .into_decoder()
        .ok()?
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let swaps_axes = matches!(
        orientation,
        image::metadata::Orientation::Rotate90
            | image::metadata::Orientation::Rotate270
            | image::metadata::Orientation::Rotate90FlipH
            | image::metadata::Orientation::Rotate270FlipH
    );
    let (display_width, display_height) = if swaps_axes {
        (source_height, source_width)
    } else {
        (source_width, source_height)
    };
    if display_width <= max_width && display_height <= max_height {
        return None;
    }
    let (target_width, target_height) = if swaps_axes {
        (max_height, max_width)
    } else {
        (max_width, max_height)
    };
    let scale = (target_width as f64 / source_width as f64)
        .min(target_height as f64 / source_height as f64)
        .min(1.0);
    let width = (source_width as f64 * scale)
        .round()
        .clamp(1.0, target_width as f64) as u32;
    let height = (source_height as f64 * scale)
        .round()
        .clamp(1.0, target_height as f64) as u32;
    let step_x = source_width as f64 / width as f64;
    let step_y = source_height as f64 / height as f64;
    let output = if interlaced {
        let mut accumulated = area_accumulators(width, height)?;
        let passes = [
            (0, 0, 8, 8),
            (4, 0, 8, 8),
            (0, 4, 4, 8),
            (2, 0, 4, 4),
            (0, 2, 2, 4),
            (1, 0, 2, 2),
            (0, 1, 1, 2),
        ];
        for (x_offset, y_offset, x_stride, y_stride) in passes {
            let samples = source_width.saturating_sub(x_offset).div_ceil(x_stride);
            let lines = source_height.saturating_sub(y_offset).div_ceil(y_stride);
            if samples == 0 {
                continue;
            }
            for line in 0..lines {
                let row = reader.next_interlaced_row().ok()??;
                let source_y = y_offset.checked_add(line.checked_mul(y_stride)?)?;
                for sample_x in 0..samples {
                    let source_x = x_offset.checked_add(sample_x.checked_mul(x_stride)?)?;
                    let pixel =
                        png_row_pixel_for_depth(row.data(), sample_x, color_type, bit_depth)?;
                    accumulate_area_pixel(
                        &mut accumulated,
                        width,
                        height,
                        step_x,
                        step_y,
                        source_x,
                        source_y,
                        pixel,
                    )?;
                }
            }
        }
        if reader.next_interlaced_row().ok()?.is_some() {
            return None;
        }
        area_accumulators_to_image(&accumulated, width, height, step_x, step_y)?
    } else {
        let mut output = image::RgbaImage::new(width, height);
        let mut current_y = 0;
        let mut current = vec![[0.0; 4]; width as usize];
        let mut next = current.clone();

        for source_y in 0..source_height {
            let row = reader.next_row().ok()??;
            let row = row.data();
            let source_y0 = f64::from(source_y);
            let source_y1 = source_y0 + 1.0;
            let first_y = (source_y0 / step_y).floor() as u32;
            let last_y = ((source_y1 / step_y).ceil() as u32)
                .saturating_sub(1)
                .min(height - 1);
            for output_y in first_y..=last_y {
                let accumulator = if output_y == current_y {
                    &mut current
                } else if output_y == current_y + 1 {
                    &mut next
                } else {
                    return None;
                };
                let output_y0 = f64::from(output_y) * step_y;
                let output_y1 = f64::from(output_y + 1) * step_y;
                let weight_y = (output_y1.min(source_y1) - output_y0.max(source_y0)).max(0.0);
                for output_x in 0..width {
                    let output_x0 = f64::from(output_x) * step_x;
                    let output_x1 = f64::from(output_x + 1) * step_x;
                    for source_x in
                        output_x0.floor() as u32..(output_x1.ceil() as u32).min(source_width)
                    {
                        let weight_x = (output_x1.min(f64::from(source_x + 1))
                            - output_x0.max(f64::from(source_x)))
                        .max(0.0);
                        let weight = weight_x * weight_y;
                        let pixel = png_row_pixel_for_depth(row, source_x, color_type, bit_depth)?;
                        let opacity = f64::from(pixel[3]) / 255.0;
                        let accumulated = &mut accumulator[output_x as usize];
                        accumulated[3] += opacity * weight;
                        for channel in 0..3 {
                            accumulated[channel] += f64::from(pixel[channel]) * opacity * weight;
                        }
                    }
                }
            }
            while current_y < height && f64::from(current_y + 1) * step_y <= source_y1 + 1e-9 {
                let area = step_x * step_y;
                for output_x in 0..width {
                    let accumulated = current[output_x as usize];
                    let mut pixel = [0; 4];
                    pixel[3] = (accumulated[3] * 255.0 / area).round().clamp(0.0, 255.0) as u8;
                    for channel in 0..3 {
                        pixel[channel] = if accumulated[3] > 0.0 {
                            (accumulated[channel] / accumulated[3])
                                .round()
                                .clamp(0.0, 255.0) as u8
                        } else {
                            0
                        };
                    }
                    output.put_pixel(output_x, current_y, image::Rgba(pixel));
                }
                current_y += 1;
                std::mem::swap(&mut current, &mut next);
                next.fill([0.0; 4]);
            }
        }
        if current_y != height {
            return None;
        }
        output
    };
    if reader.finish().is_err() {
        return None;
    }
    let mut decoded = image::DynamicImage::ImageRgba8(output);
    decoded.apply_orientation(orientation);
    Some(decoded)
}

pub(in crate::slint_ui) fn png_row_pixel(
    row: &[u8],
    x: u32,
    color_type: png::ColorType,
) -> Option<[u8; 4]> {
    let x = x as usize;
    Some(match color_type {
        png::ColorType::Grayscale => {
            let value = *row.get(x)?;
            [value, value, value, 255]
        }
        png::ColorType::GrayscaleAlpha => {
            let offset = x.checked_mul(2)?;
            let value = *row.get(offset)?;
            [value, value, value, *row.get(offset + 1)?]
        }
        png::ColorType::Rgb => {
            let offset = x.checked_mul(3)?;
            [
                *row.get(offset)?,
                *row.get(offset + 1)?,
                *row.get(offset + 2)?,
                255,
            ]
        }
        png::ColorType::Rgba => {
            let offset = x.checked_mul(4)?;
            [
                *row.get(offset)?,
                *row.get(offset + 1)?,
                *row.get(offset + 2)?,
                *row.get(offset + 3)?,
            ]
        }
        _ => return None,
    })
}

pub(in crate::slint_ui) fn png_row_pixel_for_depth(
    row: &[u8],
    x: u32,
    color_type: png::ColorType,
    bit_depth: png::BitDepth,
) -> Option<[u8; 4]> {
    match bit_depth {
        png::BitDepth::Eight => png_row_pixel(row, x, color_type),
        png::BitDepth::Sixteen => {
            let channels = match color_type {
                png::ColorType::Grayscale => 1,
                png::ColorType::GrayscaleAlpha => 2,
                png::ColorType::Rgb => 3,
                png::ColorType::Rgba => 4,
                _ => return None,
            };
            let offset = (x as usize).checked_mul(channels * 2)?;
            let sample = |channel: usize| {
                let byte = offset.checked_add(channel.checked_mul(2)?)?;
                let bytes = [*row.get(byte)?, *row.get(byte + 1)?];
                Some(((u32::from(u16::from_be_bytes(bytes)) + 128) / 257) as u8)
            };
            Some(match channels {
                1 => {
                    let value = sample(0)?;
                    [value, value, value, 255]
                }
                2 => {
                    let value = sample(0)?;
                    [value, value, value, sample(1)?]
                }
                3 => [sample(0)?, sample(1)?, sample(2)?, 255],
                4 => [sample(0)?, sample(1)?, sample(2)?, sample(3)?],
                _ => return None,
            })
        }
        _ => None,
    }
}

pub(in crate::slint_ui) fn area_accumulators(width: u32, height: u32) -> Option<Vec<[f64; 4]>> {
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    let mut accumulated = Vec::new();
    accumulated.try_reserve_exact(pixel_count).ok()?;
    accumulated.resize(pixel_count, [0.0; 4]);
    Some(accumulated)
}

pub(in crate::slint_ui) fn accumulate_area_pixel(
    accumulated: &mut [[f64; 4]],
    width: u32,
    height: u32,
    step_x: f64,
    step_y: f64,
    source_x: u32,
    source_y: u32,
    pixel: [u8; 4],
) -> Option<()> {
    let source_x0 = f64::from(source_x);
    let source_y0 = f64::from(source_y);
    let source_x1 = source_x0 + 1.0;
    let source_y1 = source_y0 + 1.0;
    let first_x = (source_x0 / step_x).floor() as u32;
    let last_x = ((source_x1 / step_x).ceil() as u32)
        .saturating_sub(1)
        .min(width - 1);
    let first_y = (source_y0 / step_y).floor() as u32;
    let last_y = ((source_y1 / step_y).ceil() as u32)
        .saturating_sub(1)
        .min(height - 1);
    let opacity = f64::from(pixel[3]) / 255.0;
    for output_y in first_y..=last_y {
        let output_y0 = f64::from(output_y) * step_y;
        let output_y1 = f64::from(output_y + 1) * step_y;
        let weight_y = (output_y1.min(source_y1) - output_y0.max(source_y0)).max(0.0);
        for output_x in first_x..=last_x {
            let output_x0 = f64::from(output_x) * step_x;
            let output_x1 = f64::from(output_x + 1) * step_x;
            let weight_x = (output_x1.min(source_x1) - output_x0.max(source_x0)).max(0.0);
            let weight = weight_x * weight_y;
            let index = (output_y as usize)
                .checked_mul(width as usize)?
                .checked_add(output_x as usize)?;
            let sums = accumulated.get_mut(index)?;
            sums[3] += opacity * weight;
            for channel in 0..3 {
                sums[channel] += f64::from(pixel[channel]) * opacity * weight;
            }
        }
    }
    Some(())
}

pub(in crate::slint_ui) fn area_accumulators_to_image(
    accumulated: &[[f64; 4]],
    width: u32,
    height: u32,
    step_x: f64,
    step_y: f64,
) -> Option<image::RgbaImage> {
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    if accumulated.len() != pixel_count {
        return None;
    }
    let area = step_x * step_y;
    let mut output = image::RgbaImage::new(width, height);
    for output_y in 0..height {
        for output_x in 0..width {
            let sums = accumulated[output_y as usize * width as usize + output_x as usize];
            let mut pixel = [0; 4];
            pixel[3] = (sums[3] * 255.0 / area).round().clamp(0.0, 255.0) as u8;
            for channel in 0..3 {
                pixel[channel] = if sums[3] > 0.0 {
                    (sums[channel] / sums[3]).round().clamp(0.0, 255.0) as u8
                } else {
                    0
                };
            }
            output.put_pixel(output_x, output_y, image::Rgba(pixel));
        }
    }
    Some(output)
}

pub(in crate::slint_ui) fn decode_scaled_tiff(
    path: &std::path::Path,
    max_width: u32,
    max_height: u32,
) -> Option<image::DynamicImage> {
    use std::io::{BufReader, Read};

    let mut signature = [0; 4];
    BufReader::new(std::fs::File::open(path).ok()?)
        .read_exact(&mut signature)
        .ok()?;
    if ![*b"II*\0", *b"MM\0*", *b"II+\0", *b"MM\0+"].contains(&signature) {
        return None;
    }

    let mut limits = tiff::decoder::Limits::default();
    limits.decoding_buffer_size = 64 * 1024 * 1024;
    let mut decoder = tiff::decoder::Decoder::new(BufReader::new(std::fs::File::open(path).ok()?))
        .ok()?
        .with_limits(limits);
    let (source_width, source_height) = decoder.dimensions().ok()?;
    let orientation = decoder
        .find_tag_unsigned::<u16>(tiff::tags::Tag::Orientation)
        .ok()
        .flatten()
        .and_then(|value| u8::try_from(value).ok())
        .and_then(image::metadata::Orientation::from_exif)
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let (channels, bit_depth) = match decoder.colortype().ok()? {
        tiff::ColorType::Gray(bits) if matches!(bits, 8 | 16 | 32) => (1, bits),
        tiff::ColorType::GrayA(bits) if matches!(bits, 8 | 16 | 32) => (2, bits),
        tiff::ColorType::RGB(bits) if matches!(bits, 8 | 16 | 32) => (3, bits),
        tiff::ColorType::RGBA(bits) if matches!(bits, 8 | 16 | 32) => (4, bits),
        _ => return None,
    };
    let sample_type = decoder
        .image_coding_unit_layout(tiff::decoder::TiffCodingUnit(0))
        .ok()?
        .sample_type?;
    if !matches!(
        (bit_depth, sample_type),
        (8, tiff::decoder::DecodingSampleType::U8)
            | (8, tiff::decoder::DecodingSampleType::I8)
            | (16, tiff::decoder::DecodingSampleType::U16)
            | (16, tiff::decoder::DecodingSampleType::I16)
            | (16, tiff::decoder::DecodingSampleType::F16)
            | (32, tiff::decoder::DecodingSampleType::F32)
    ) {
        return None;
    }
    let chunk_type = decoder.get_chunk_type();
    let (chunk_width, chunk_height) = decoder.chunk_dimensions();
    if chunk_width == 0
        || chunk_height == 0
        || (chunk_type == tiff::decoder::ChunkType::Strip && chunk_width != source_width)
    {
        return None;
    }
    let chunks_across = source_width.div_ceil(chunk_width);
    let chunks_down = source_height.div_ceil(chunk_height);
    let spatial_chunks = chunks_across.checked_mul(chunks_down)?;
    let chunk_count = match chunk_type {
        tiff::decoder::ChunkType::Strip => decoder.strip_count().ok()?,
        tiff::decoder::ChunkType::Tile => decoder.tile_count().ok()?,
    };
    let planar_chunk_count = spatial_chunks.checked_mul(channels as u32)?;
    let planes = if chunk_count == spatial_chunks {
        1
    } else if chunk_count == planar_chunk_count {
        channels
    } else {
        return None;
    };
    let swaps_axes = matches!(
        orientation,
        image::metadata::Orientation::Rotate90
            | image::metadata::Orientation::Rotate270
            | image::metadata::Orientation::Rotate90FlipH
            | image::metadata::Orientation::Rotate270FlipH
    );
    let (display_width, display_height) = if swaps_axes {
        (source_height, source_width)
    } else {
        (source_width, source_height)
    };
    // image's TIFF decoder rejects floating-point grayscale even when no downscaling is needed.
    let requires_custom_color_conversion =
        matches!(
            sample_type,
            tiff::decoder::DecodingSampleType::I8
                | tiff::decoder::DecodingSampleType::I16
                | tiff::decoder::DecodingSampleType::F16
        ) || (sample_type == tiff::decoder::DecodingSampleType::F32 && channels <= 2);
    if display_width <= max_width
        && display_height <= max_height
        && !requires_custom_color_conversion
    {
        return None;
    }
    let (target_width, target_height) = if swaps_axes {
        (max_height, max_width)
    } else {
        (max_width, max_height)
    };
    let scale = (target_width as f64 / source_width as f64)
        .min(target_height as f64 / source_height as f64)
        .min(1.0);
    let width = (source_width as f64 * scale)
        .round()
        .clamp(1.0, target_width as f64) as u32;
    let height = (source_height as f64 * scale)
        .round()
        .clamp(1.0, target_height as f64) as u32;
    let step_x = f64::from(source_width) / f64::from(width);
    let step_y = f64::from(source_height) / f64::from(height);
    if chunk_type == tiff::decoder::ChunkType::Tile {
        let mut accumulated = area_accumulators(width, height)?;
        for tile_index in 0..spatial_chunks {
            let tile_x = (tile_index % chunks_across).checked_mul(chunk_width)?;
            let tile_y = (tile_index / chunks_across).checked_mul(chunk_height)?;
            let (tile_data_width, tile_data_height) = decoder.chunk_data_dimensions(tile_index);
            if tile_data_width != chunk_width.min(source_width - tile_x)
                || tile_data_height != chunk_height.min(source_height - tile_y)
            {
                return None;
            }
            let (chunk_pixels, layout) = read_tiff_coding_unit(
                &mut decoder,
                tile_index,
                planes,
                channels,
                sample_type,
                tile_data_width,
                tile_data_height,
            )?;
            for local_y in 0..tile_data_height {
                for local_x in 0..tile_data_width {
                    let source_x = tile_x.checked_add(local_x)?;
                    let source_y = tile_y.checked_add(local_y)?;
                    accumulate_area_pixel(
                        &mut accumulated,
                        width,
                        height,
                        step_x,
                        step_y,
                        source_x,
                        source_y,
                        tiff_coding_unit_pixel(&chunk_pixels, &layout, channels, local_x, local_y)?,
                    )?;
                }
            }
        }
        let output = area_accumulators_to_image(&accumulated, width, height, step_x, step_y)?;
        let mut decoded = image::DynamicImage::ImageRgba8(output);
        decoded.apply_orientation(orientation);
        return Some(decoded);
    }
    let strip_height = chunk_height;
    let mut output = image::RgbaImage::new(width, height);
    let mut current_y = 0;
    let mut current = vec![[0.0; 4]; width as usize];
    let mut next = current.clone();

    for chunk_index in 0..spatial_chunks {
        let (chunk_width, chunk_height) = decoder.chunk_data_dimensions(chunk_index);
        if chunk_width != source_width {
            return None;
        }
        let (chunk_pixels, layout) = read_tiff_coding_unit(
            &mut decoder,
            chunk_index,
            planes,
            channels,
            sample_type,
            chunk_width,
            chunk_height,
        )?;
        let chunk_y = chunk_index.checked_mul(strip_height)?;
        if chunk_y.checked_add(chunk_height)? > source_height {
            return None;
        }
        for local_y in 0..chunk_height {
            let source_y = chunk_y + local_y;
            let source_y0 = f64::from(source_y);
            let source_y1 = source_y0 + 1.0;
            let first_y = (source_y0 / step_y).floor() as u32;
            let last_y = ((source_y1 / step_y).ceil() as u32)
                .saturating_sub(1)
                .min(height - 1);
            for output_y in first_y..=last_y {
                let accumulator = if output_y == current_y {
                    &mut current
                } else if output_y == current_y + 1 {
                    &mut next
                } else {
                    return None;
                };
                let output_y0 = f64::from(output_y) * step_y;
                let output_y1 = f64::from(output_y + 1) * step_y;
                let weight_y = (output_y1.min(source_y1) - output_y0.max(source_y0)).max(0.0);
                for output_x in 0..width {
                    let output_x0 = f64::from(output_x) * step_x;
                    let output_x1 = f64::from(output_x + 1) * step_x;
                    for source_x in
                        output_x0.floor() as u32..(output_x1.ceil() as u32).min(source_width)
                    {
                        let weight_x = (output_x1.min(f64::from(source_x + 1))
                            - output_x0.max(f64::from(source_x)))
                        .max(0.0);
                        let weight = weight_x * weight_y;
                        let pixel = tiff_coding_unit_pixel(
                            &chunk_pixels,
                            &layout,
                            channels,
                            source_x,
                            local_y,
                        )?;
                        let opacity = f64::from(pixel[3]) / 255.0;
                        let accumulated = &mut accumulator[output_x as usize];
                        accumulated[3] += opacity * weight;
                        for channel in 0..3 {
                            accumulated[channel] += f64::from(pixel[channel]) * opacity * weight;
                        }
                    }
                }
            }
            while current_y < height && f64::from(current_y + 1) * step_y <= source_y1 + 1e-9 {
                let area = step_x * step_y;
                for output_x in 0..width {
                    let accumulated = current[output_x as usize];
                    let mut pixel = [0; 4];
                    pixel[3] = (accumulated[3] * 255.0 / area).round().clamp(0.0, 255.0) as u8;
                    for channel in 0..3 {
                        pixel[channel] = if accumulated[3] > 0.0 {
                            (accumulated[channel] / accumulated[3])
                                .round()
                                .clamp(0.0, 255.0) as u8
                        } else {
                            0
                        };
                    }
                    output.put_pixel(output_x, current_y, image::Rgba(pixel));
                }
                current_y += 1;
                std::mem::swap(&mut current, &mut next);
                next.fill([0.0; 4]);
            }
        }
    }
    if current_y != height {
        return None;
    }
    let mut decoded = image::DynamicImage::ImageRgba8(output);
    decoded.apply_orientation(orientation);
    Some(decoded)
}

pub(in crate::slint_ui) fn read_tiff_coding_unit<R: std::io::Read + std::io::Seek>(
    decoder: &mut tiff::decoder::Decoder<R>,
    chunk_index: u32,
    planes: usize,
    channels: usize,
    sample_type: tiff::decoder::DecodingSampleType,
    width: u32,
    height: u32,
) -> Option<(Vec<u8>, tiff::decoder::BufferLayoutPreference)> {
    if decoder.chunk_data_dimensions(chunk_index) != (width, height) {
        return None;
    }
    let layout = decoder
        .image_coding_unit_layout(tiff::decoder::TiffCodingUnit(chunk_index))
        .ok()?;
    if layout.planes != planes
        || (planes != 1 && planes != channels)
        || layout.sample_type != Some(sample_type)
        || layout.complete_len > 64 * 1024 * 1024
    {
        return None;
    }
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(layout.complete_len).ok()?;
    pixels.resize(layout.complete_len, 0);
    decoder
        .read_coding_unit_bytes(tiff::decoder::TiffCodingUnit(chunk_index), &mut pixels)
        .ok()?;
    Some((pixels, layout))
}

pub(in crate::slint_ui) fn tiff_coding_unit_pixel(
    data: &[u8],
    layout: &tiff::decoder::BufferLayoutPreference,
    channels: usize,
    x: u32,
    y: u32,
) -> Option<[u8; 4]> {
    let sample_type = layout.sample_type?;
    let bytes_per_sample = match sample_type {
        tiff::decoder::DecodingSampleType::U8 | tiff::decoder::DecodingSampleType::I8 => 1,
        tiff::decoder::DecodingSampleType::U16
        | tiff::decoder::DecodingSampleType::I16
        | tiff::decoder::DecodingSampleType::F16 => 2,
        tiff::decoder::DecodingSampleType::F32 => 4,
        _ => return None,
    };
    let row_offset = (y as usize).checked_mul(layout.row_stride?.get())?;
    let mut samples = [0; 4];
    let sample_at = |offset: usize| -> Option<u8> {
        let end = offset.checked_add(bytes_per_sample)?;
        let bytes = data.get(offset..end)?;
        Some(match sample_type {
            tiff::decoder::DecodingSampleType::U8 | tiff::decoder::DecodingSampleType::I8 => {
                *bytes.first()?
            }
            tiff::decoder::DecodingSampleType::U16 | tiff::decoder::DecodingSampleType::I16 => {
                let value = u16::from_ne_bytes(bytes.try_into().ok()?);
                ((u32::from(value) + 128) / 257) as u8
            }
            tiff::decoder::DecodingSampleType::F16 => {
                (f16_to_f32(u16::from_ne_bytes(bytes.try_into().ok()?)).clamp(0.0, 1.0) * 255.0)
                    .round() as u8
            }
            tiff::decoder::DecodingSampleType::F32 => {
                (f32::from_ne_bytes(bytes.try_into().ok()?)
                    .clamp(0.0, 1.0)
                    .mul_add(255.0, 0.0)
                    .round()) as u8
            }
            _ => return None,
        })
    };
    if layout.planes == 1 {
        let start = row_offset.checked_add(
            (x as usize)
                .checked_mul(channels)?
                .checked_mul(bytes_per_sample)?,
        )?;
        for (channel, sample) in samples.iter_mut().take(channels).enumerate() {
            *sample = sample_at(start.checked_add(channel.checked_mul(bytes_per_sample)?)?)?;
        }
    } else {
        if layout.planes != channels {
            return None;
        }
        let sample_offset = row_offset.checked_add((x as usize).checked_mul(bytes_per_sample)?)?;
        let plane_stride = layout.plane_stride?.get();
        for (channel, sample) in samples.iter_mut().take(channels).enumerate() {
            let offset = channel
                .checked_mul(plane_stride)?
                .checked_add(sample_offset)?;
            *sample = sample_at(offset)?;
        }
    }
    Some(match channels {
        1 => [samples[0], samples[0], samples[0], 255],
        2 => [samples[0], samples[0], samples[0], samples[1]],
        3 => [samples[0], samples[1], samples[2], 255],
        4 => [samples[0], samples[1], samples[2], samples[3]],
        _ => return None,
    })
}

pub(in crate::slint_ui) fn f16_to_f32(bits: u16) -> f32 {
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let exponent = i32::from((bits >> 10) & 0x1f);
    let fraction = f32::from(bits & 0x03ff);
    match exponent {
        0 => sign * fraction * 2.0_f32.powi(-24),
        0x1f if fraction == 0.0 => sign * f32::INFINITY,
        0x1f => f32::NAN,
        _ => sign * (1.0 + fraction / 1024.0) * 2.0_f32.powi(exponent - 15),
    }
}
