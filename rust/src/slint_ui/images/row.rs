use super::*;

pub(in crate::slint_ui) fn start_row_image_worker(
    window: &ListWindow,
) -> (Arc<AtomicU64>, PendingRowImageRequest) {
    let generation = Arc::new(AtomicU64::new(0));
    let pending = Arc::new((Mutex::new(None::<RowImageRequest>), Condvar::new()));
    let generation_for_worker = generation.clone();
    let pending_for_worker = pending.clone();
    let weak = window.as_weak();
    thread::spawn(move || {
        let mut cache = HashMap::new();
        let mut order = std::collections::VecDeque::new();
        let mut cache_bytes = 0usize;
        loop {
            let request = {
                let (latest, ready) = &*pending_for_worker;
                let mut latest = latest.lock().unwrap();
                while latest.is_none() {
                    latest = ready.wait(latest).unwrap();
                }
                latest.take().unwrap()
            };
            if generation_for_worker.load(Ordering::Acquire) != request.generation {
                continue;
            }
            let (list_max_width, list_max_height) =
                (request.list_max_width, request.list_max_height);
            let (cover_max_width, cover_max_height) =
                (request.cover_max_width, request.cover_max_height);
            let list_artwork = request.list_artwork.as_str();
            let mut output = Vec::with_capacity(request.rows.len());
            for input in request.rows {
                if generation_for_worker.load(Ordering::Acquire) != request.generation {
                    break;
                }
                let logo = Path::new(&input.logo_path)
                    .is_file()
                    .then_some(input.logo_path.as_str());
                let square = Path::new(&input.square_cover_path)
                    .is_file()
                    .then_some(input.square_cover_path.as_str());
                let portrait = Path::new(&input.cover_path)
                    .is_file()
                    .then_some(input.cover_path.as_str());
                let list_image_path = input
                    .load_list_image
                    .then(|| match list_artwork {
                        "portrait" => portrait.or(square).or(logo),
                        "square" => square.or(portrait).or(logo),
                        _ => logo.or(square).or(portrait),
                    })
                    .flatten()
                    .map(str::to_owned);
                let list_is_logo =
                    logo.is_some_and(|logo| list_image_path.as_deref() == Some(logo));
                let load_covers = input.selected || input.load_grid_covers;
                let cover_image_path = if load_covers {
                    portrait.or(square).map(str::to_owned)
                } else {
                    None
                };
                let square_cover_image_path = if load_covers {
                    square.or(portrait).map(str::to_owned)
                } else {
                    None
                };
                let logo_image_path = if input.selected {
                    logo.map(str::to_owned)
                } else {
                    None
                };
                output.push(RowImageOutput {
                    list_is_logo,
                    list_image: if input.load_list_image {
                        row_image_pixels(
                            list_image_path.as_deref(),
                            list_max_width,
                            list_max_height,
                            list_is_logo,
                            &mut cache,
                            &mut order,
                            &mut cache_bytes,
                        )
                    } else {
                        None
                    },
                    cover_image: row_image_pixels(
                        cover_image_path.as_deref(),
                        cover_max_width,
                        cover_max_height,
                        false,
                        &mut cache,
                        &mut order,
                        &mut cache_bytes,
                    ),
                    square_cover_image: row_image_pixels(
                        square_cover_image_path.as_deref(),
                        cover_max_width,
                        cover_max_height,
                        false,
                        &mut cache,
                        &mut order,
                        &mut cache_bytes,
                    ),
                    logo_image: row_image_pixels(
                        logo_image_path.as_deref(),
                        // The detail logo is displayed much larger than a carousel thumbnail.
                        cover_max_width.saturating_mul(2),
                        cover_max_height.saturating_mul(2),
                        true,
                        &mut cache,
                        &mut order,
                        &mut cache_bytes,
                    ),
                    list_image_path,
                    cover_image_path,
                    square_cover_image_path,
                    logo_image_path,
                    input,
                });
            }
            if generation_for_worker.load(Ordering::Acquire) != request.generation {
                continue;
            }
            let generation = generation_for_worker.clone();
            let request_generation = request.generation;
            if weak
                .upgrade_in_event_loop(move |window| {
                    if generation.load(Ordering::Acquire) != request_generation {
                        return;
                    }
                    let model = window.get_games();
                    let Some(rows) = model.as_any().downcast_ref::<VecModel<GameRow>>() else {
                        return;
                    };
                    for result in output {
                        let RowImageOutput {
                            input,
                            list_is_logo,
                            list_image_path,
                            cover_image_path,
                            square_cover_image_path,
                            logo_image_path,
                            list_image,
                            cover_image,
                            square_cover_image,
                            logo_image,
                        } = result;
                        let Some(mut row) = rows.row_data(input.index) else {
                            continue;
                        };
                        if row.id.as_str() != input.id.as_str()
                            || row.logo_path.as_str() != input.logo_path.as_str()
                            || row.square_cover_path.as_str() != input.square_cover_path.as_str()
                            || row.cover_path.as_str() != input.cover_path.as_str()
                        {
                            continue;
                        }
                        row.list_is_logo = list_is_logo;
                        row.list_image = slint_row_image(list_image, list_image_path.as_deref());
                        row.cover_image = slint_row_image(cover_image, cover_image_path.as_deref());
                        row.square_cover_image =
                            slint_row_image(square_cover_image, square_cover_image_path.as_deref());
                        let selected_logo = slint_row_image(logo_image, logo_image_path.as_deref());
                        if window.get_session_id().as_str() == row.id.as_str() {
                            window.set_session_cover(if row.cover_image.size().width > 0 {
                                row.cover_image.clone()
                            } else {
                                row.square_cover_image.clone()
                            });
                        }
                        if input.selected {
                            window.set_selected_cover_portrait(row.cover_image.clone());
                            window.set_selected_cover_square(row.square_cover_image.clone());
                            window.set_selected_cover_logo(selected_logo.clone());
                            let selected_image = match window.get_cover_format().as_str() {
                                "logo" if selected_logo.size().width > 0 => selected_logo,
                                "square" if row.square_cover_image.size().width > 0 => {
                                    row.square_cover_image.clone()
                                }
                                _ => row.cover_image.clone(),
                            };
                            window.set_selected_cover(selected_image);
                        }
                        rows.set_row_data(input.index, row);
                    }
                })
                .is_err()
            {
                break;
            }
        }
    });
    (generation, pending)
}

const ROW_IMAGE_CACHE_LIMIT_BYTES: usize = 64 * 1024 * 1024;
pub(in crate::slint_ui) const ROW_IMAGE_MAX_WIDTH: u32 = 2560;
pub(in crate::slint_ui) const ROW_IMAGE_MAX_HEIGHT: u32 = 1440;

pub(in crate::slint_ui) fn row_image_pixels(
    path: Option<&str>,
    max_width: u32,
    max_height: u32,
    trim_logo: bool,
    cache: &mut HashMap<(String, u128, u64, u32, u32, bool), Arc<RowImagePixels>>,
    order: &mut std::collections::VecDeque<(String, u128, u64, u32, u32, bool)>,
    cache_bytes: &mut usize,
) -> Option<Arc<RowImagePixels>> {
    let path = path.map(clean_image_path)?;
    let max_width = max_width.clamp(1, ROW_IMAGE_MAX_WIDTH);
    let max_height = max_height.clamp(1, ROW_IMAGE_MAX_HEIGHT);
    let metadata = std::fs::metadata(Path::new(&path)).ok()?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |time| time.as_nanos());
    let key = (
        path.to_owned(),
        modified,
        metadata.len(),
        max_width,
        max_height,
        trim_logo,
    );
    if let Some(pixels) = cache.get(&key) {
        return Some(pixels.clone());
    }
    let path = Path::new(path);
    // shortcut: 8-bit TIFF blocks up to 64 MiB stream; extend other layouts when needed.
    let (decode_width, decode_height) = if trim_logo {
        (ROW_IMAGE_MAX_WIDTH, ROW_IMAGE_MAX_HEIGHT)
    } else {
        (max_width, max_height)
    };
    let pixels = if let Some(decoded) = decode_scaled_jpeg(path, decode_width, decode_height) {
        row_image_from_raster(decoded, max_width, max_height, trim_logo)
    } else if let Some(decoded) = decode_scaled_png(path, decode_width, decode_height) {
        row_image_from_raster(decoded, max_width, max_height, trim_logo)
    } else if let Some(decoded) = decode_scaled_tiff(path, decode_width, decode_height) {
        row_image_from_raster(decoded, max_width, max_height, trim_logo)
    } else if let Ok(decoded) = decode_raster_image(path) {
        row_image_from_raster(decoded, max_width, max_height, trim_logo)
    } else {
        let (svg_max_width, svg_max_height) = if trim_logo {
            (ROW_IMAGE_MAX_WIDTH, ROW_IMAGE_MAX_HEIGHT)
        } else {
            (max_width, max_height)
        };
        row_image_from_raster(
            image::DynamicImage::ImageRgba8(rasterize_svg(path, svg_max_width, svg_max_height)?),
            max_width,
            max_height,
            trim_logo,
        )
    };
    if pixels.cache_bytes <= ROW_IMAGE_CACHE_LIMIT_BYTES {
        while cache_bytes.saturating_add(pixels.cache_bytes) > ROW_IMAGE_CACHE_LIMIT_BYTES {
            let Some(oldest) = order.pop_front() else {
                break;
            };
            if let Some(old) = cache.remove(&oldest) {
                *cache_bytes = cache_bytes.saturating_sub(old.cache_bytes);
            }
        }
        *cache_bytes += pixels.cache_bytes;
        order.push_back(key.clone());
        cache.insert(key, pixels.clone());
    }
    Some(pixels)
}

thread_local! {
    static SVG_OPTIONS: RefCell<resvg::usvg::Options<'static>> = {
        let mut options = resvg::usvg::Options::default();
        options.fontdb_mut().load_system_fonts();
        // Qt's SVG renderer uses sRGB for filter primitives, even when SVG requests linearRGB.
        options.style_sheet = Some("* { color-interpolation-filters: sRGB !important; }".into());
        RefCell::new(options)
    };
}

pub(in crate::slint_ui) fn rasterize_svg(
    path: &Path,
    max_width: u32,
    max_height: u32,
) -> Option<image::RgbaImage> {
    let data = std::fs::read(path).ok()?;
    let tree = SVG_OPTIONS.with(|options| {
        let mut options = options.borrow_mut();
        options.resources_dir = path.parent().map(Path::to_path_buf);
        resvg::usvg::Tree::from_data(&data, &options).ok()
    })?;
    let (max_width, max_height) = (max_width.max(1), max_height.max(1));
    let size = tree.size();
    let scale = (max_width as f32 / size.width())
        .min(max_height as f32 / size.height())
        .min(1.0);
    let width = (size.width() * scale).round().clamp(1.0, max_width as f32) as u32;
    let height = (size.height() * scale)
        .round()
        .clamp(1.0, max_height as f32) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    image::RgbaImage::from_raw(width, height, pixmap.take_demultiplied())
}

pub(in crate::slint_ui) fn row_image_from_raster(
    decoded: image::DynamicImage,
    max_width: u32,
    max_height: u32,
    trim_logo: bool,
) -> Arc<RowImagePixels> {
    let (first_width, first_height) = if trim_logo {
        (ROW_IMAGE_MAX_WIDTH, ROW_IMAGE_MAX_HEIGHT)
    } else {
        (max_width, max_height)
    };
    let mut pixels = scale_dynamic_raster(decoded, first_width, first_height);
    if trim_logo {
        pixels = trim_transparent_logo_canvas(pixels);
        pixels = scale_row_raster(pixels, max_width, max_height);
    }
    let (width, height) = pixels.dimensions();
    let rgba = pixels.into_raw();
    Arc::new(RowImagePixels {
        width,
        height,
        cache_bytes: rgba.len(),
        rgba,
    })
}

pub(in crate::slint_ui) fn scale_row_raster(
    image: image::RgbaImage,
    max_width: u32,
    max_height: u32,
) -> image::RgbaImage {
    let (source_width, source_height) = image.dimensions();
    let max_width = max_width.max(1);
    let max_height = max_height.max(1);
    if source_width <= max_width && source_height <= max_height {
        return image;
    }
    scale_raster_pixels(
        source_width,
        source_height,
        max_width,
        max_height,
        |x, y| *image.get_pixel(x, y),
    )
}

pub(in crate::slint_ui) fn scale_dynamic_raster(
    image: image::DynamicImage,
    max_width: u32,
    max_height: u32,
) -> image::RgbaImage {
    use image::GenericImageView;

    let (source_width, source_height) = image.dimensions();
    let max_width = max_width.max(1);
    let max_height = max_height.max(1);
    if source_width <= max_width && source_height <= max_height {
        return image.into_rgba8();
    }
    match image {
        image::DynamicImage::ImageRgba8(image) => scale_row_raster(image, max_width, max_height),
        image => scale_raster_pixels(
            source_width,
            source_height,
            max_width,
            max_height,
            |x, y| image.get_pixel(x, y),
        ),
    }
}

pub(in crate::slint_ui) fn scale_raster_pixels(
    source_width: u32,
    source_height: u32,
    max_width: u32,
    max_height: u32,
    mut pixel_at: impl FnMut(u32, u32) -> image::Rgba<u8>,
) -> image::RgbaImage {
    let scale = (max_width as f64 / source_width as f64)
        .min(max_height as f64 / source_height as f64)
        .min(1.0);
    let width = (source_width as f64 * scale)
        .round()
        .clamp(1.0, max_width as f64) as u32;
    let height = (source_height as f64 * scale)
        .round()
        .clamp(1.0, max_height as f64) as u32;
    let step_x = source_width as f64 / width as f64;
    let step_y = source_height as f64 / height as f64;
    let mut scaled = image::RgbaImage::new(width, height);
    for y in 0..height {
        let y0 = y as f64 * step_y;
        let y1 = (y + 1) as f64 * step_y;
        for x in 0..width {
            let x0 = x as f64 * step_x;
            let x1 = (x + 1) as f64 * step_x;
            let mut premultiplied = [0.0; 3];
            let mut alpha = 0.0;
            for source_y in y0.floor() as u32..(y1.ceil() as u32).min(source_height) {
                let weight_y = (y1.min(source_y as f64 + 1.0) - y0.max(source_y as f64)).max(0.0);
                for source_x in x0.floor() as u32..(x1.ceil() as u32).min(source_width) {
                    let weight_x =
                        (x1.min(source_x as f64 + 1.0) - x0.max(source_x as f64)).max(0.0);
                    let weight = weight_x * weight_y;
                    let pixel = pixel_at(source_x, source_y);
                    let opacity = f64::from(pixel[3]) / 255.0;
                    alpha += opacity * weight;
                    for channel in 0..3 {
                        premultiplied[channel] += f64::from(pixel[channel]) * opacity * weight;
                    }
                }
            }
            let area = (x1 - x0) * (y1 - y0);
            let output_alpha = (alpha * 255.0 / area).round().clamp(0.0, 255.0) as u8;
            let mut pixel = [0; 4];
            for channel in 0..3 {
                pixel[channel] = if alpha > 0.0 {
                    (premultiplied[channel] / alpha).round().clamp(0.0, 255.0) as u8
                } else {
                    0
                };
            }
            pixel[3] = output_alpha;
            scaled.put_pixel(x, y, image::Rgba(pixel));
        }
    }
    scaled
}

pub(in crate::slint_ui) fn trim_transparent_logo_canvas(
    image: image::RgbaImage,
) -> image::RgbaImage {
    let (width, height) = image.dimensions();
    let (mut left, mut right, mut top, mut bottom) = (width, 0, height, 0);
    for (x, y, pixel) in image.enumerate_pixels() {
        if pixel[3] != 0 {
            left = left.min(x);
            right = right.max(x + 1);
            top = top.min(y);
            bottom = bottom.max(y + 1);
        }
    }
    if right > left && bottom > top {
        image::imageops::crop_imm(&image, left, top, right - left, bottom - top).to_image()
    } else {
        image
    }
}

pub(in crate::slint_ui) fn slint_row_image(
    pixels: Option<Arc<RowImagePixels>>,
    path: Option<&str>,
) -> Image {
    if let Some(pixels) = pixels {
        row_pixels_to_image(&pixels)
    } else {
        image(path)
    }
}

pub(in crate::slint_ui) fn row_pixels_to_image(pixels: &RowImagePixels) -> Image {
    Image::from_rgba8(SharedPixelBuffer::clone_from_slice(
        &pixels.rgba,
        pixels.width,
        pixels.height,
    ))
}

pub(in crate::slint_ui) fn row_image_bounds(window: &ListWindow) -> (u32, u32, u32, u32) {
    let scale = window.window().scale_factor().max(1.0);
    let size = window.window().size().to_logical(scale);
    let (width, height) = (size.width, size.height);
    let body_height = (height - 192.0).max(200.0);
    let side = matches!(window.get_list_side().as_str(), "left" | "right");
    let artwork_scale = window.get_list_artwork_scale() as f32 / 100.0;
    let focus_zoom = window.get_focus_zoom() as f32 / 100.0;
    let cover_zoom = window.get_cover_zoom() as f32 / 100.0;
    let carousel_width = if side {
        width * 0.35
    } else {
        (width - 40.0).min(2200.0).max(1.0)
    };
    let carousel_height = if side {
        body_height
    } else {
        (body_height * 0.48 - 24.0).max(80.0)
    };
    let list_width = if side {
        (carousel_width * 0.72).min(360.0 * artwork_scale * focus_zoom)
    } else {
        carousel_width.min(300.0 * artwork_scale * focus_zoom)
    };
    let list_height = if side {
        let horizontal_carousel_height = (body_height * 0.48 - 24.0).max(80.0);
        carousel_height.min(
            (horizontal_carousel_height - 16.0)
                .max(1.0)
                .min(horizontal_carousel_height * 0.72),
        )
    } else {
        carousel_height * 0.72
    };
    let hero_width = if side {
        880.0_f32.min(width * 0.65 - 48.0).max(1.0)
    } else {
        1100.0_f32.min(width - 64.0).max(1.0)
    };
    let hero_height = if side {
        body_height
    } else {
        (body_height * 0.65 - 32.0).max(1.0)
    };
    let cover_width = (260.0 * cover_zoom).min(hero_width * if side { 0.65 } else { 0.28 });
    let cover_height = if side {
        (body_height * 0.52).min(cover_width * 1.5 + 16.0)
    } else {
        514.0_f32.min(hero_height)
    };
    let list_pixels = |logical: f32| (logical.max(1.0) * scale * 2.0).ceil().max(1.0) as u32;
    let cover_pixels = |logical: f32| (logical.max(1.0) * scale).ceil().max(1.0) as u32;
    (
        list_pixels(list_width),
        list_pixels(list_height),
        cover_pixels(cover_width),
        cover_pixels(cover_height),
    )
}

pub(in crate::slint_ui) fn update_row_images(
    window: &ListWindow,
    loaded: &mut std::collections::HashSet<usize>,
    generation: &AtomicU64,
    pending: &PendingRowImageRequest,
) {
    let model = window.get_games();
    let Some(rows) = model.as_any().downcast_ref::<VecModel<GameRow>>() else {
        return;
    };
    let count = rows.row_count();
    let request_generation = generation.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
    if count == 0 {
        loaded.clear();
        window.set_visible_game_indices(ModelRc::new(VecModel::from(Vec::<i32>::new())));
        *pending.0.lock().unwrap() = None;
        return;
    }

    let selected = (window.get_selected_index().max(0) as usize).min(count - 1);
    let radius = (window.get_visible_image_radius().max(0) as usize).min(count / 2);
    let grid = window.get_library_layout().as_str() == "grid";
    let indices = if grid {
        let page_size = window.get_grid_page_size().max(1) as usize;
        let start = selected / page_size * page_size;
        (start..(start + page_size).min(count))
            .map(|index| index as i32)
            .collect()
    } else {
        visible_carousel_indices(selected, count, radius)
    };
    window.set_visible_game_indices(ModelRc::new(VecModel::from(indices.clone())));
    let desired = indices
        .into_iter()
        .map(|index| index as usize)
        .collect::<std::collections::HashSet<_>>();

    for index in loaded.difference(&desired).copied().collect::<Vec<_>>() {
        if let Some(mut row) = rows.row_data(index) {
            row.cover_image = Image::default();
            row.square_cover_image = Image::default();
            row.list_image = Image::default();
            rows.set_row_data(index, row);
        }
    }
    let inputs = desired
        .iter()
        .filter_map(|index| {
            let mut row = rows.row_data(*index)?;
            let load_grid_covers = grid;
            let load_list_image = !grid;
            if !load_list_image {
                row.list_image = Image::default();
            }
            if *index != selected && !load_grid_covers {
                row.cover_image = Image::default();
                row.square_cover_image = Image::default();
            }
            let input = RowImageInput {
                index: *index,
                id: row.id.to_string(),
                logo_path: row.logo_path.to_string(),
                square_cover_path: row.square_cover_path.to_string(),
                cover_path: row.cover_path.to_string(),
                selected: *index == selected,
                load_grid_covers,
                load_list_image,
            };
            rows.set_row_data(*index, row);
            Some(input)
        })
        .collect();
    let (list_max_width, list_max_height, cover_max_width, cover_max_height) =
        row_image_bounds(window);
    *loaded = desired;
    *pending.0.lock().unwrap() = Some(RowImageRequest {
        generation: request_generation,
        list_max_width,
        list_max_height,
        cover_max_width,
        cover_max_height,
        list_artwork: window.get_list_artwork().to_string(),
        rows: inputs,
    });
    pending.1.notify_one();
}
