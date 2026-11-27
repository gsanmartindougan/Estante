use super::*;

pub(in crate::slint_ui) fn decode_wbmp(
    path: &std::path::Path,
) -> Result<image::DynamicImage, image::ImageError> {
    use std::io::{Error, ErrorKind};

    let bytes = std::fs::read(path)?;
    let invalid = || image::ImageError::IoError(Error::new(ErrorKind::InvalidData, "invalid WBMP"));
    if bytes.get(..2) != Some(&[0, 0][..]) {
        return Err(invalid());
    }
    let mut offset = 2;
    let width = read_wbmp_integer(&bytes, &mut offset).ok_or_else(invalid)?;
    let height = read_wbmp_integer(&bytes, &mut offset).ok_or_else(invalid)?;
    if width == 0 || height == 0 {
        return Err(invalid());
    }
    let row_bytes = width.checked_add(7).ok_or_else(invalid)? / 8;
    let data_bytes = (row_bytes as usize)
        .checked_mul(height as usize)
        .ok_or_else(invalid)?;
    let end = offset.checked_add(data_bytes).ok_or_else(invalid)?;
    let data = bytes.get(offset..end).ok_or_else(invalid)?;
    let rgba_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(invalid)?;
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(rgba_bytes).map_err(|_| invalid())?;
    for y in 0..height as usize {
        let row = &data[y * row_bytes as usize..][..row_bytes as usize];
        for x in 0..width as usize {
            let pixel = if row[x / 8] & (0x80 >> (x % 8)) != 0 {
                [255, 255, 255, 255]
            } else {
                [0, 0, 0, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    image::RgbaImage::from_raw(width, height, rgba)
        .map(image::DynamicImage::ImageRgba8)
        .ok_or_else(invalid)
}

pub(in crate::slint_ui) fn read_wbmp_integer(bytes: &[u8], offset: &mut usize) -> Option<u32> {
    let mut value = 0_u32;
    for _ in 0..5 {
        let byte = *bytes.get(*offset)?;
        *offset += 1;
        value = value
            .checked_mul(128)?
            .checked_add(u32::from(byte & 0x7f))?;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

// shortcut: rejects a first JP2 variant to match Qt without a JP2 plugin; decode if that changes.

pub(in crate::slint_ui) fn decode_icns(
    path: &std::path::Path,
) -> Result<image::DynamicImage, image::ImageError> {
    use std::io::{Error, ErrorKind};

    let bytes = std::fs::read(path)?;
    let invalid = || image::ImageError::IoError(Error::new(ErrorKind::InvalidData, "invalid ICNS"));
    let header = bytes.get(..8).ok_or_else(invalid)?;
    let end = u32::from_be_bytes(header[4..8].try_into().map_err(|_| invalid())?) as usize;
    if &header[..4] != b"icns" || end < 8 || end > bytes.len() {
        return Err(invalid());
    }
    let mut chunks = Vec::new();
    let mut containers = vec![(&bytes[8..end], 0_usize)];
    while let Some((container, offset)) = containers.last().copied() {
        if offset == container.len() {
            containers.pop();
            continue;
        }
        let header_end = offset.checked_add(8).ok_or_else(invalid)?;
        let chunk_header = container.get(offset..header_end).ok_or_else(invalid)?;
        let kind: [u8; 4] = chunk_header[..4].try_into().map_err(|_| invalid())?;
        let chunk_size =
            u32::from_be_bytes(chunk_header[4..8].try_into().map_err(|_| invalid())?) as usize;
        if chunk_size < 8 {
            return Err(invalid());
        }
        let chunk_end = offset.checked_add(chunk_size).ok_or_else(invalid)?;
        if chunk_end > container.len() {
            return Err(invalid());
        }
        let payload = &container[header_end..chunk_end];
        containers.last_mut().unwrap().1 = chunk_end;
        if matches!(&kind, b"tile" | b"over" | b"open" | b"drop" | b"odrp") {
            containers.push((payload, 0));
        } else {
            chunks.push((kind, payload));
        }
    }

    for (kind, payload) in &chunks {
        if payload.starts_with(b"\x89PNG\r\n\x1a\n") {
            let reader = image::ImageReader::with_format(
                std::io::Cursor::new(payload),
                image::ImageFormat::Png,
            );
            let mut decoder = reader.into_decoder().map_err(|_| invalid())?;
            let orientation = decoder
                .orientation()
                .unwrap_or(image::metadata::Orientation::NoTransforms);
            let mut image = image::DynamicImage::from_decoder(decoder).map_err(|_| invalid())?;
            image.apply_orientation(orientation);
            return Ok(image);
        }
        if payload.starts_with(b"\0\0\0\x0cjP  \r\n\x87\n") {
            return Err(invalid());
        }
        let (width, mask_kind, depth) = match kind {
            b"is32" => (16, *b"s8mk", 32),
            b"il32" => (32, *b"l8mk", 32),
            b"ih32" => (48, *b"h8mk", 32),
            b"it32" => (128, *b"t8mk", 32),
            b"ics4" => (16, *b"s8mk", 4),
            b"ics8" => (16, *b"s8mk", 8),
            b"icl4" => (32, *b"l8mk", 4),
            b"icl8" => (32, *b"l8mk", 8),
            b"ich4" => (48, *b"h8mk", 4),
            b"ich8" => (48, *b"h8mk", 8),
            b"ict4" => (128, *b"t8mk", 4),
            b"ict8" => (128, *b"t8mk", 8),
            b"ics#" => (16, *b"s8mk", 1),
            b"icl#" => (32, *b"l8mk", 1),
            b"ich#" => (48, *b"h8mk", 1),
            b"ict#" => (128, *b"t8mk", 1),
            _ => continue,
        };
        let external_mask = chunks
            .iter()
            .find(|(candidate, _)| *candidate == mask_kind)
            .map(|(_, data)| *data);
        let decoded = match depth {
            32 => decode_icns_rle24(payload, external_mask, width),
            1 => decode_icns_mono(payload, width),
            4 | 8 => decode_icns_palette(payload, external_mask, width, depth),
            _ => None,
        };
        if let Some(image) = decoded {
            return Ok(image);
        }
        return Err(invalid());
    }
    Err(invalid())
}

pub(in crate::slint_ui) fn decode_icns_rle24(
    data: &[u8],
    alpha: Option<&[u8]>,
    size: u32,
) -> Option<image::DynamicImage> {
    let pixels = (size as usize).checked_mul(size as usize)?;
    if alpha.is_some_and(|alpha| alpha.len() < pixels) {
        return None;
    }
    let mut offset = usize::from(data.starts_with(&[0, 0, 0, 0])) * 4;
    let mut channels = Vec::with_capacity(3);
    for _ in 0..3 {
        let mut channel = Vec::with_capacity(pixels);
        while channel.len() < pixels {
            let packet = *data.get(offset)?;
            offset += 1;
            if packet < 128 {
                let count = usize::from(packet) + 1;
                let end = offset.checked_add(count)?;
                channel.extend_from_slice(data.get(offset..end)?);
                offset = end;
            } else {
                let count = usize::from(packet - 125).min(pixels - channel.len());
                let value = *data.get(offset)?;
                offset += 1;
                channel.resize(channel.len().checked_add(count)?, value);
            }
        }
        channels.push(channel);
    }
    let mut rgba = Vec::with_capacity(pixels.checked_mul(4)?);
    for index in 0..pixels {
        rgba.extend_from_slice(&[
            channels[0][index],
            channels[1][index],
            channels[2][index],
            alpha.map_or(255, |mask| mask[index]),
        ]);
    }
    image::RgbaImage::from_raw(size, size, rgba).map(image::DynamicImage::ImageRgba8)
}

pub(in crate::slint_ui) fn decode_icns_palette(
    data: &[u8],
    alpha: Option<&[u8]>,
    size: u32,
    depth: u8,
) -> Option<image::DynamicImage> {
    let palette = icns_palette(depth)?;
    let pixels = (size as usize).checked_mul(size as usize)?;
    let image_bytes = pixels.checked_mul(usize::from(depth))?.checked_div(8)?;
    if data.len() < image_bytes || alpha.is_some_and(|mask| mask.len() < pixels) {
        return None;
    }
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(pixels.checked_mul(4)?).ok()?;
    for index in 0..pixels {
        let color_index = match depth {
            4 if index % 2 == 0 => data[index / 2] >> 4,
            4 => data[index / 2] & 0x0f,
            8 => data[index],
            _ => return None,
        } as usize;
        let [red, green, blue] = *palette.get(color_index)?;
        rgba.extend_from_slice(&[red, green, blue, alpha.map_or(255, |mask| mask[index])]);
    }
    image::RgbaImage::from_raw(size, size, rgba).map(image::DynamicImage::ImageRgba8)
}

pub(in crate::slint_ui) fn decode_icns_mono(data: &[u8], size: u32) -> Option<image::DynamicImage> {
    let pixels = (size as usize).checked_mul(size as usize)?;
    let plane_bytes = pixels.checked_add(7)?.checked_div(8)?;
    if data.len() < plane_bytes.checked_mul(2)? {
        return None;
    }
    let (bitmap, mask) = data.split_at(plane_bytes);
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(pixels.checked_mul(4)?).ok()?;
    for index in 0..pixels {
        let bit = 0x80 >> (index % 8);
        let color = if bitmap[index / 8] & bit == 0 { 255 } else { 0 };
        let alpha = if mask[index / 8] & bit == 0 { 0 } else { 255 };
        rgba.extend_from_slice(&[color, color, color, alpha]);
    }
    image::RgbaImage::from_raw(size, size, rgba).map(image::DynamicImage::ImageRgba8)
}

pub(in crate::slint_ui) fn icns_palette(depth: u8) -> Option<&'static [[u8; 3]]> {
    static PALETTES: std::sync::OnceLock<[Vec<[u8; 3]>; 2]> = std::sync::OnceLock::new();
    let palettes = PALETTES.get_or_init(|| {
        let mut palettes = [Vec::with_capacity(16), Vec::with_capacity(256)];
        let mut palette_index = 0;
        for line in include_str!("../../../ui/icns_palette.txt").lines() {
            match line {
                "[4]" => palette_index = 0,
                "[8]" => palette_index = 1,
                color if color.len() == 6 => {
                    if let Ok(color) = u32::from_str_radix(color, 16) {
                        palettes[palette_index].push([
                            (color >> 16) as u8,
                            (color >> 8) as u8,
                            color as u8,
                        ]);
                    }
                }
                _ => {}
            }
        }
        palettes
    });
    match depth {
        4 => Some(&palettes[0]),
        8 => Some(&palettes[1]),
        _ => None,
    }
}

pub(in crate::slint_ui) fn decode_xbm(
    path: &std::path::Path,
) -> Result<image::DynamicImage, image::ImageError> {
    use std::io::{Error, ErrorKind};

    let source = std::fs::read_to_string(path)?;
    let source = strip_c_comments(&source);
    let invalid = || image::ImageError::IoError(Error::new(ErrorKind::InvalidData, "invalid XBM"));
    let define = |suffix: &str| {
        source.lines().find_map(|line| {
            let mut parts = line.split_whitespace();
            (parts.next() == Some("#define") && parts.next()?.ends_with(suffix))
                .then(|| parts.next()?.parse::<u32>().ok())
                .flatten()
        })
    };
    let width = define("_width").ok_or_else(invalid)?;
    let height = define("_height").ok_or_else(invalid)?;
    if width == 0 || height == 0 {
        return Err(invalid());
    }
    let bits_index = source.find("_bits").ok_or_else(invalid)?;
    let declaration_start = source[..bits_index].rfind("static").unwrap_or(0);
    let short_rows = source[declaration_start..bits_index]
        .split_whitespace()
        .any(|word| word == "short");
    let array_start = bits_index + source[bits_index..].find('{').ok_or_else(invalid)? + 1;
    let array_end = array_start + source[array_start..].find('}').ok_or_else(invalid)?;
    let mut data = Vec::new();
    for token in source[array_start..array_end].split(|ch: char| ch == ',' || ch.is_whitespace()) {
        if token.is_empty() {
            continue;
        }
        let token = token.trim_end_matches(|ch| matches!(ch, 'u' | 'U' | 'l' | 'L'));
        let value = if let Some(hex) = token
            .strip_prefix("0x")
            .or_else(|| token.strip_prefix("0X"))
        {
            u16::from_str_radix(hex, 16).map_err(|_| invalid())?
        } else {
            token.parse::<i32>().map_err(|_| invalid())? as u16
        };
        if short_rows {
            data.extend_from_slice(&value.to_le_bytes());
        } else {
            data.push(value as u8);
        }
    }
    let row_bytes = if short_rows {
        width.checked_add(15).ok_or_else(invalid)? / 16 * 2
    } else {
        width.checked_add(7).ok_or_else(invalid)? / 8
    } as usize;
    let data_bytes = row_bytes.checked_mul(height as usize).ok_or_else(invalid)?;
    if data.len() < data_bytes {
        return Err(invalid());
    }
    let rgba_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(invalid)?;
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(rgba_bytes).map_err(|_| invalid())?;
    for y in 0..height as usize {
        let row = &data[y * row_bytes..][..row_bytes];
        for x in 0..width as usize {
            let black = row[x / 8] & (1 << (x % 8)) != 0;
            let pixel = if black {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    image::RgbaImage::from_raw(width, height, rgba)
        .map(image::DynamicImage::ImageRgba8)
        .ok_or_else(invalid)
}

pub(in crate::slint_ui) fn strip_c_comments(source: &str) -> String {
    let mut result = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    let (mut in_string, mut escaped) = (false, false);
    while let Some(ch) = chars.next() {
        if in_string {
            result.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
            result.push(ch);
        } else if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            while let Some(ch) = chars.next() {
                if ch == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
                if ch == '\n' {
                    result.push('\n');
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            for ch in chars.by_ref() {
                if ch == '\n' {
                    result.push('\n');
                    break;
                }
            }
        } else {
            result.push(ch);
        }
    }
    result
}

pub(in crate::slint_ui) fn decode_xpm(
    path: &std::path::Path,
) -> Result<image::DynamicImage, image::ImageError> {
    use std::io::{Error, ErrorKind};

    let source = std::fs::read_to_string(path)?;
    let invalid = || image::ImageError::IoError(Error::new(ErrorKind::InvalidData, "invalid XPM"));
    let strings = if let Some(source) = source.trim_start().strip_prefix("! XPM2") {
        source
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    } else {
        read_xpm_strings(&strip_c_comments(&source)).ok_or_else(invalid)?
    };
    let mut values = strings.first().ok_or_else(invalid)?.split_whitespace();
    let width = values
        .next()
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or_else(invalid)?;
    let height = values
        .next()
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or_else(invalid)?;
    let color_count = values
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .ok_or_else(invalid)?;
    let chars_per_pixel = values
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .ok_or_else(invalid)?;
    if width == 0 || height == 0 {
        return Err(invalid());
    }
    let row_bytes = (width as usize)
        .checked_mul(chars_per_pixel)
        .ok_or_else(invalid)?;
    let needed_strings = color_count
        .checked_add(height as usize)
        .and_then(|count| count.checked_add(1))
        .ok_or_else(invalid)?;
    if strings.len() < needed_strings {
        return Err(invalid());
    }

    let mut colors = std::collections::HashMap::with_capacity(color_count);
    for line in &strings[1..=color_count] {
        if line.len() < chars_per_pixel {
            return Err(invalid());
        }
        let key = line.as_bytes()[..chars_per_pixel].to_vec();
        let definition = line.get(chars_per_pixel..).ok_or_else(invalid)?;
        let color = parse_xpm_color(definition).ok_or_else(invalid)?;
        colors.insert(key, color);
    }

    let rgba_bytes = row_bytes
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(invalid)?;
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(rgba_bytes).map_err(|_| invalid())?;
    for row in &strings[color_count + 1..needed_strings] {
        let bytes = row.as_bytes();
        if bytes.len() < row_bytes {
            return Err(invalid());
        }
        for key in bytes[..row_bytes].chunks_exact(chars_per_pixel) {
            rgba.extend_from_slice(&colors.get(key).ok_or_else(invalid)?.0);
        }
    }
    image::RgbaImage::from_raw(width, height, rgba)
        .map(image::DynamicImage::ImageRgba8)
        .ok_or_else(invalid)
}

pub(in crate::slint_ui) fn read_xpm_strings(source: &str) -> Option<Vec<String>> {
    let bytes = source.as_bytes();
    let mut strings = Vec::new();
    let mut offset = 0;
    while offset < bytes.len() {
        if bytes[offset] != b'"' {
            offset += 1;
            continue;
        }
        offset += 1;
        let mut value = Vec::new();
        let mut closed = false;
        while offset < bytes.len() {
            let byte = bytes[offset];
            offset += 1;
            match byte {
                b'"' => {
                    closed = true;
                    break;
                }
                b'\\' => {
                    let escape = *bytes.get(offset)?;
                    offset += 1;
                    match escape {
                        b'\n' => {}
                        b'\r' if bytes.get(offset) == Some(&b'\n') => offset += 1,
                        b'0'..=b'7' => {
                            let mut octal = u16::from(escape - b'0');
                            for _ in 0..2 {
                                if let Some(next @ b'0'..=b'7') = bytes.get(offset).copied() {
                                    octal = octal * 8 + u16::from(next - b'0');
                                    offset += 1;
                                } else {
                                    break;
                                }
                            }
                            value.push(octal as u8);
                        }
                        b'x' => {
                            let start = offset;
                            let mut hex = 0_u16;
                            while let Some(next) = bytes.get(offset).copied() {
                                let Some(digit) = (next as char).to_digit(16) else {
                                    break;
                                };
                                hex = hex.checked_mul(16)?.checked_add(digit as u16)?;
                                offset += 1;
                            }
                            if offset == start {
                                return None;
                            }
                            value.push(hex as u8);
                        }
                        b'a' => value.push(7),
                        b'b' => value.push(8),
                        b'f' => value.push(12),
                        b'n' => value.push(b'\n'),
                        b'r' => value.push(b'\r'),
                        b't' => value.push(b'\t'),
                        b'v' => value.push(11),
                        other => value.push(other),
                    }
                }
                _ => value.push(byte),
            }
        }
        if !closed {
            return None;
        }
        strings.push(String::from_utf8(value).ok()?);
    }
    Some(strings)
}

pub(in crate::slint_ui) fn parse_xpm_color(definition: &str) -> Option<image::Rgba<u8>> {
    let mut fields: Vec<(&str, String)> = Vec::new();
    let mut current = None;
    for token in definition.split_whitespace() {
        if matches!(token, "c" | "g" | "g4" | "m" | "s") {
            current = Some(token);
            fields.push((token, String::new()));
        } else if current.is_some() {
            let value = &mut fields.last_mut()?.1;
            if !value.is_empty() {
                value.push(' ');
            }
            value.push_str(token);
        }
    }
    for key in ["c", "g", "g4", "m", "s"] {
        if let Some((_, value)) = fields.iter().find(|(field, _)| *field == key) {
            let value = value.trim();
            if value.eq_ignore_ascii_case("none") || value.eq_ignore_ascii_case("transparent") {
                return Some(image::Rgba([0, 0, 0, 0]));
            }
            if let Some(hex) = value.strip_prefix('#') {
                if ![3, 6, 9, 12].contains(&hex.len()) {
                    return None;
                }
                let component_digits = hex.len() / 3;
                let max = (1_u32 << (component_digits * 4)) - 1;
                let mut rgb = [0; 3];
                for (index, component) in rgb.iter_mut().enumerate() {
                    let start = index * component_digits;
                    let value =
                        u32::from_str_radix(&hex[start..start + component_digits], 16).ok()?;
                    *component = ((value * 255 + max / 2) / max) as u8;
                }
                return Some(image::Rgba([rgb[0], rgb[1], rgb[2], 255]));
            }
            let normalized = normalize_xpm_color_name(value);
            if let Some(rgb) = xpm_named_color(&normalized) {
                return Some(image::Rgba([rgb[0], rgb[1], rgb[2], 255]));
            }
        }
    }
    None
}

pub(in crate::slint_ui) fn normalize_xpm_color_name(name: &str) -> String {
    name.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

pub(in crate::slint_ui) fn xpm_named_color(name: &str) -> Option<[u8; 3]> {
    if let Some(level) = name
        .strip_prefix("gray")
        .or_else(|| name.strip_prefix("grey"))
        .and_then(|level| level.parse::<u8>().ok())
        .filter(|level| *level <= 100)
    {
        let value = (u16::from(level) * 255 / 100) as u8;
        return Some([value; 3]);
    }
    match name {
        "green" => return Some([0, 255, 0]),
        "gray" | "grey" => return Some([190, 190, 190]),
        "maroon" => return Some([176, 48, 96]),
        "purple" => return Some([160, 32, 240]),
        _ => {}
    }
    Some(xpm_color_names().get(name).copied().unwrap_or([0, 0, 0]))
}

pub(in crate::slint_ui) fn xpm_color_names() -> &'static std::collections::HashMap<String, [u8; 3]>
{
    static COLORS: std::sync::OnceLock<std::collections::HashMap<String, [u8; 3]>> =
        std::sync::OnceLock::new();
    COLORS.get_or_init(|| {
        let mut colors = std::collections::HashMap::new();
        for entry in include_str!("../../../ui/xpm_colors.txt").lines() {
            if let Some((name, value)) = entry.split_once('=')
                && let Ok(value) = u32::from_str_radix(value, 16)
            {
                colors.insert(
                    name.to_owned(),
                    [(value >> 16) as u8, (value >> 8) as u8, value as u8],
                );
            }
        }
        for path in [
            "/usr/share/X11/rgb.txt",
            "/etc/X11/rgb.txt",
            "/usr/lib/X11/rgb.txt",
            "/usr/X11R6/lib/X11/rgb.txt",
        ] {
            if let Ok(contents) = std::fs::read_to_string(path) {
                for line in contents
                    .lines()
                    .filter(|line| !line.trim_start().starts_with('!'))
                {
                    let mut parts = line.split_whitespace();
                    let (Some(red), Some(green), Some(blue)) =
                        (parts.next(), parts.next(), parts.next())
                    else {
                        continue;
                    };
                    let (Ok(red), Ok(green), Ok(blue)) =
                        (red.parse::<u8>(), green.parse::<u8>(), blue.parse::<u8>())
                    else {
                        continue;
                    };
                    let name = parts.collect::<String>();
                    if !name.is_empty() {
                        colors.insert(normalize_xpm_color_name(&name), [red, green, blue]);
                    }
                }
                break;
            }
        }
        colors
    })
}
