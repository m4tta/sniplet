use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

use directories::UserDirs;
use image::{RgbImage, RgbaImage};

use crate::{ExportFormat, PlatformError, Result, Settings};

pub fn default_export_directory() -> Result<PathBuf> {
    let user = UserDirs::new().ok_or(PlatformError::UserDirectoryUnavailable)?;
    let base = user.picture_dir().unwrap_or_else(|| user.home_dir());
    Ok(base.join("Sniplet"))
}

/// A new, empty file for an automatic save: `Sniplet 2026-12-08 at 14.03.22.png` in the
/// screenshots folder, local time now. The file is created, so no other save can pick it.
pub fn auto_save_path(settings: &Settings) -> Result<PathBuf> {
    let directory = match &settings.screenshot_directory {
        Some(directory) => directory.clone(),
        None => default_export_directory()?,
    };
    let now = jiff::ZonedDateTime::now().datetime();
    reserve_auto_save_path_at(&directory, settings.format, now)
}

/// Pick the path for `now` and reserve it: create the folder, then create the file with
/// `create_new`. A name that is taken gets ` (2)`, ` (3)` and so on, so a file is never
/// reused, and two calls never return the same path.
pub fn reserve_auto_save_path_at(
    directory: &Path,
    format: ExportFormat,
    now: jiff::civil::DateTime,
) -> Result<PathBuf> {
    let write_error = |path: &Path, source| PlatformError::WriteFile {
        path: path.to_owned(),
        source,
    };
    std::fs::create_dir_all(directory).map_err(|source| write_error(directory, source))?;
    let stem = now.strftime("Sniplet %Y-%m-%d at %H.%M.%S").to_string();
    let extension = format.extension();
    for n in 1.. {
        let name = if n == 1 {
            format!("{stem}.{extension}")
        } else {
            format!("{stem} ({n}).{extension}")
        };
        let path = directory.join(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(write_error(&path, error)),
        }
    }
    unreachable!("an unbounded sequence has a free name")
}

/// Saving at 1x leaves the editable source and clipboard image at full resolution. An image
/// already at 1x is borrowed, not copied.
pub fn image_at_1x(image: &RgbaImage, scale: f32) -> Cow<'_, RgbaImage> {
    if !scale.is_finite() || scale <= 1.0 {
        return Cow::Borrowed(image);
    }
    let width = (image.width() as f32 / scale).round().max(1.0) as u32;
    let height = (image.height() as f32 / scale).round().max(1.0) as u32;
    let filter = image::imageops::FilterType::Lanczos3;
    Cow::Owned(image::imageops::resize(image, width, height, filter))
}

/// Removes path separators, control characters, reserved Windows characters,
/// traversal components, and problematic trailing characters from a filename stem.
pub fn sanitize_filename(input: &str) -> String {
    let mut result = String::with_capacity(input.len().min(120));
    let mut previous_was_space = false;
    for character in input.chars().take(120) {
        let safe = !character.is_control()
            && !matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
            );
        if !safe {
            continue;
        }
        if character.is_whitespace() {
            if !previous_was_space && !result.is_empty() {
                result.push(' ');
            }
            previous_was_space = true;
        } else {
            result.push(character);
            previous_was_space = false;
        }
    }
    let result = result.trim_matches([' ', '.']).to_owned();
    if result.is_empty() || result == "." || result == ".." || is_windows_reserved(&result) {
        "Sniplet Screenshot".to_owned()
    } else {
        result
    }
}

fn is_windows_reserved(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || base
            .strip_prefix("COM")
            .or_else(|| base.strip_prefix("LPT"))
            .is_some_and(|suffix| {
                matches!(suffix, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")
            })
}

pub fn export_image(image: &RgbaImage, path: &Path, format: ExportFormat) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|source| PlatformError::WriteFile {
        path: parent.to_owned(),
        source,
    })?;
    let saved = match format {
        // JPEG has no alpha: drop it, as `DynamicImage::into_rgb8` does.
        ExportFormat::Jpeg => {
            let rgb = image
                .as_raw()
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|&[red, green, blue, _]| [red, green, blue])
                .collect();
            RgbImage::from_raw(image.width(), image.height(), rgb)
                .expect("three channels for every pixel")
                .save_with_format(path, image::ImageFormat::Jpeg)
        }
        ExportFormat::Png => image.save_with_format(path, image::ImageFormat::Png),
        ExportFormat::Webp => image.save_with_format(path, image::ImageFormat::WebP),
    };
    saved.map_err(PlatformError::Image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_at_1x_uses_the_capture_scale_and_preserves_standard_images() {
        let image = RgbaImage::from_pixel(600, 400, image::Rgba([20, 40, 60, 255]));
        assert_eq!(image_at_1x(&image, 2.0).dimensions(), (300, 200));
        assert_eq!(image_at_1x(&image, 1.5).dimensions(), (400, 267));
        for scale in [1.0, 0.0, f32::NAN, f32::INFINITY] {
            assert!(matches!(image_at_1x(&image, scale), Cow::Borrowed(same) if *same == image));
        }
    }

    #[test]
    fn automatic_save_names_use_the_time_and_reserve_each_file() {
        let root = tempfile::tempdir().unwrap();
        // The folder does not exist yet: the call creates it.
        let directory = root.path().join("shots");
        let now = jiff::civil::date(2026, 12, 8).at(14, 3, 22, 0);
        let reserve = |format| reserve_auto_save_path_at(&directory, format, now).unwrap();
        let first = reserve(ExportFormat::Png);
        assert_eq!(first, directory.join("Sniplet 2026-12-08 at 14.03.22.png"));
        // No write between the calls: the second call still gets a new name.
        let second = reserve(ExportFormat::Png);
        assert_eq!(
            second,
            directory.join("Sniplet 2026-12-08 at 14.03.22 (2).png")
        );
        let jpeg = reserve(ExportFormat::Jpeg);
        assert_eq!(jpeg, directory.join("Sniplet 2026-12-08 at 14.03.22.jpg"));
        let third = reserve(ExportFormat::Png);
        assert_eq!(
            third,
            directory.join("Sniplet 2026-12-08 at 14.03.22 (3).png")
        );
        let webp = reserve(ExportFormat::Webp);
        assert_eq!(webp.extension().unwrap(), "webp");
        for path in [&first, &second, &jpeg, &third, &webp] {
            assert_eq!(std::fs::metadata(path).unwrap().len(), 0, "{path:?}");
        }
    }

    #[test]
    fn export_writes_over_a_reserved_empty_file_in_every_format() {
        let directory = tempfile::tempdir().unwrap();
        let now = jiff::civil::date(2026, 12, 8).at(14, 3, 22, 0);
        let image = RgbaImage::from_pixel(8, 6, image::Rgba([20, 40, 60, 255]));
        for format in [ExportFormat::Png, ExportFormat::Jpeg, ExportFormat::Webp] {
            let path = reserve_auto_save_path_at(directory.path(), format, now).unwrap();
            export_image(&image, &path, format).unwrap();
            assert_eq!(image::image_dimensions(&path).unwrap(), (8, 6));
        }
    }

    #[test]
    fn reserving_fails_when_the_folder_cannot_be_made() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("file");
        std::fs::write(&file, b"x").unwrap();
        let now = jiff::civil::date(2026, 12, 8).at(14, 3, 22, 0);
        assert!(reserve_auto_save_path_at(&file.join("sub"), ExportFormat::Png, now).is_err());
    }

    #[test]
    fn automatic_save_uses_the_screenshots_folder_or_the_default() {
        let directory = tempfile::tempdir().unwrap();
        let settings = Settings {
            screenshot_directory: Some(directory.path().to_owned()),
            ..Settings::default()
        };
        let path = auto_save_path(&settings).unwrap();
        assert_eq!(path.parent().unwrap(), directory.path());
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("Sniplet ")
        );
        let default = auto_save_path(&Settings::default()).unwrap();
        assert_eq!(
            default.parent().unwrap(),
            default_export_directory().unwrap()
        );
    }

    #[test]
    fn sanitizes_untrusted_filename_stems() {
        assert_eq!(
            sanitize_filename(r#"  report: <final>/..\\?.  "#),
            "report final"
        );
        assert_eq!(sanitize_filename("../"), "Sniplet Screenshot");
        assert_eq!(sanitize_filename("CON"), "Sniplet Screenshot");
        assert_eq!(sanitize_filename("a\t  b"), "a b");
    }
}
