//! Automatic save into the screenshots folder: each switch alone, and together.
use sniplet_platform::{AutoSave, Settings};

use super::*;
use crate::tools::Tool;

fn tool(tool: Tool) -> String {
    format!("tool-{}", tool as usize)
}

/// An editor that saves into a temp folder with the given switches.
fn saving(auto_save: AutoSave) -> (Harness, tempfile::TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let mut h = editor();
    let settings = Settings {
        screenshot_directory: Some(folder.path().to_owned()),
        auto_save,
        hide_after_export: false,
        ..Settings::default()
    };
    h.update(|editor| editor.settings = settings);
    (h, folder)
}

fn files(folder: &tempfile::TempDir) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    files
}

/// The capture a `Capture` command would load, with its after-capture work.
fn capture(h: &mut Harness) {
    h.update(|editor| {
        let document = Document::new(sniplet_core::demo_image(400, 300));
        crate::capture::after_capture(editor, &document);
        editor.load(document, "Screen captured");
    });
    h.settle();
}

#[test]
fn nothing_is_saved_when_every_switch_is_off() {
    let (mut h, folder) = saving(AutoSave::default());
    capture(&mut h);
    h.press("ctrl-c");
    assert!(files(&folder).is_empty());
    assert!(h.editor().auto_saved.is_none());
}

#[test]
fn nothing_is_saved_when_the_main_switch_is_off_whatever_the_options_hold() {
    let (mut h, folder) = saving(AutoSave {
        enabled: false,
        on_capture: true,
        on_copy: true,
        on_save: true,
    });
    capture(&mut h);
    h.press("ctrl-c");
    h.press("ctrl-s");
    assert!(files(&folder).is_empty());
    assert!(h.editor().auto_saved.is_none());
    assert!(h.editor().last_saved.is_none());
}

#[test]
fn a_capture_is_saved_when_on_capture_is_on() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        ..AutoSave::default()
    });
    capture(&mut h);
    let [file] = files(&folder).try_into().unwrap();
    assert!(
        file.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("Sniplet ")
    );
    assert_eq!(h.editor().auto_saved.as_ref(), Some(&file));
    assert_eq!(h.editor().last_saved.as_ref(), Some(&file));
    assert!(
        h.editor().status.starts_with("Saved "),
        "{}",
        h.editor().status
    );
    assert_eq!(
        image::open(&file).unwrap().to_rgba8(),
        sniplet_core::demo_image(400, 300)
    );
}

#[test]
fn an_image_opened_from_disk_is_not_a_capture() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        ..AutoSave::default()
    });
    let source = tempfile::tempdir().unwrap();
    let path = source.path().join("opened.png");
    sniplet_core::demo_image(40, 30).save(&path).unwrap();
    h.update(|editor| editor.load_path(path));
    h.settle();
    assert!(files(&folder).is_empty());
}

#[test]
fn save_writes_to_the_folder_when_on_save_is_on() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: false,
        on_save: true,
        ..AutoSave::default()
    });
    h.press("ctrl-s");
    let [file] = files(&folder).try_into().unwrap();
    assert_eq!(h.editor().last_saved.as_ref(), Some(&file));
    // A second save writes the same file.
    h.press("ctrl-s");
    assert_eq!(files(&folder), [file]);
}

#[test]
fn copy_saves_only_when_on_copy_is_on() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: false,
        on_copy: true,
        ..AutoSave::default()
    });
    h.press("ctrl-c");
    let status = h.editor().status.clone();
    // A failed copy saves nothing and shows its error. A good copy saves one file.
    if status.starts_with("Image copied") {
        assert_eq!(files(&folder).len(), 1, "{status}");
        assert!(status.contains("saved Sniplet "), "{status}");
    } else {
        assert!(files(&folder).is_empty(), "{status}");
    }
}

#[test]
fn a_capture_save_and_a_later_save_share_one_file_with_the_latest_edits() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        on_copy: true,
        on_save: true,
    });
    capture(&mut h);
    let [file] = files(&folder).try_into().unwrap();
    let plain = image::open(&file).unwrap().to_rgba8();

    h.click(&tool(Tool::Rectangle));
    h.drag_image((70.0, 30.0), (180.0, 120.0));
    h.press("ctrl-s");
    assert_eq!(files(&folder), std::slice::from_ref(&file));
    let edited = image::open(&file).unwrap().to_rgba8();
    assert_ne!(edited, plain);
    assert_eq!(edited, h.export());

    // A copy writes the same file, and a new capture gets its own.
    h.press("ctrl-c");
    assert_eq!(files(&folder), std::slice::from_ref(&file));
    capture(&mut h);
    assert_eq!(files(&folder).len(), 2);
}

/// Whole image, then a selection, then the whole image again: the selection has its own
/// file, and the document's file keeps the full image.
#[test]
fn a_selection_saves_to_its_own_file_and_leaves_the_documents_file_alone() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        on_save: true,
        ..AutoSave::default()
    });
    capture(&mut h);
    let [document_file] = files(&folder).try_into().unwrap();
    let size = |path: &std::path::Path| image::image_dimensions(path).unwrap();
    assert_eq!(size(&document_file), (400, 300));

    h.update(|e| e.selection = Some(sniplet_core::ImageRect::new(100.0, 80.0, 70.0, 50.0)));
    h.press("ctrl-s");
    let after_selection = files(&folder);
    assert_eq!(after_selection.len(), 2);
    let selection_file = after_selection
        .iter()
        .find(|file| **file != document_file)
        .unwrap()
        .clone();
    assert_eq!(size(&selection_file), (70, 50));
    assert_eq!(size(&document_file), (400, 300));
    assert_eq!(h.editor().auto_saved.as_ref(), Some(&document_file));
    assert_eq!(h.editor().last_saved.as_ref(), Some(&selection_file));
    assert!(
        h.editor().status.starts_with("Saved "),
        "{}",
        h.editor().status
    );

    // The whole image goes back to the document's file.
    h.update(|e| e.selection = None);
    h.press("ctrl-s");
    assert_eq!(files(&folder), after_selection);
    assert_eq!(size(&document_file), (400, 300));
    assert_eq!(h.editor().last_saved.as_ref(), Some(&document_file));

    // A second selection save is a third file.
    h.update(|e| e.selection = Some(sniplet_core::ImageRect::new(100.0, 80.0, 70.0, 50.0)));
    h.press("ctrl-s");
    assert_eq!(files(&folder).len(), 3);
    assert_eq!(size(&document_file), (400, 300));
}

#[test]
fn a_new_document_ignores_a_late_selection_save() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: false,
        on_save: true,
        ..AutoSave::default()
    });
    capture(&mut h);
    h.update(|e| e.selection = Some(sniplet_core::ImageRect::new(100.0, 80.0, 70.0, 50.0)));
    // The save starts, and a new document loads before the result is handled.
    h.update(|e| {
        e.command(super::super::Command::Save, &mut rune::Tx::default());
        e.selection = None;
        e.load(Document::new(sniplet_core::demo_image(40, 30)), "Next");
    });
    h.settle();
    assert_eq!(files(&folder).len(), 1);
    assert!(h.editor().last_saved.is_none());
}

#[test]
fn captures_in_the_same_second_get_different_files() {
    let folder = tempfile::tempdir().unwrap();
    let now = jiff::civil::date(2026, 12, 8).at(14, 3, 22, 0);
    let reserve = || {
        sniplet_platform::reserve_auto_save_path_at(
            folder.path(),
            sniplet_platform::ExportFormat::Png,
            now,
        )
        .unwrap()
    };
    assert_ne!(reserve(), reserve());
    assert_eq!(files(&folder).len(), 2);
}

/// A reserved file that cannot be written: empty and read-only. `None` when this user can
/// write it anyway (root).
#[cfg(unix)]
fn unwritable(folder: &tempfile::TempDir) -> Option<std::path::PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let path = folder.path().join("reserved.png");
    std::fs::write(&path, b"").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o444)).unwrap();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .is_err()
        .then_some(path)
}

#[test]
fn a_capture_whose_folder_cannot_be_made_shows_the_error_and_still_loads() {
    let blocker = tempfile::NamedTempFile::new().unwrap();
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        ..AutoSave::default()
    });
    let bad = blocker.path().join("shots");
    h.update(|e| e.settings.screenshot_directory = Some(bad));
    capture(&mut h);
    let status = h.editor().status.clone();
    assert_ne!(status, "Screen captured");
    assert!(!status.starts_with("Saved "), "{status}");
    assert!(h.editor().document.is_some());
    assert!(h.editor().auto_saved.is_none());
    assert!(files(&folder).is_empty());
    // The error is shown once: the next load shows its own label.
    h.update(|e| e.load(Document::new(sniplet_core::demo_image(40, 30)), "Next"));
    assert_eq!(h.editor().status, "Next");
}

#[cfg(unix)]
#[test]
fn a_failed_write_after_a_capture_loads_is_shown_and_forgets_the_removed_file() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        on_save: true,
        ..AutoSave::default()
    });
    let Some(path) = unwritable(&folder) else {
        return;
    };
    // The document's file is reserved and cannot be written: a frame writes it.
    h.update(|e| e.auto_saved = Some(path.clone()));
    h.update(|e| {
        let document = Document::new(sniplet_core::demo_image(400, 300));
        crate::capture::after(e, &document, true);
        e.load(document, "Screen captured");
    });
    assert_ne!(h.editor().status, "Screen captured");
    assert!(!h.editor().status.starts_with("Saved "));
    // The empty file is gone, so the name is free for anyone: the document forgets it.
    assert!(!path.exists());
    assert!(h.editor().auto_saved.is_none());

    // The next save reserves a new name and succeeds.
    h.press("ctrl-s");
    let [file] = files(&folder).try_into().unwrap();
    assert_ne!(file, path);
    assert_eq!(h.editor().auto_saved.as_ref(), Some(&file));
    assert!(h.editor().status.starts_with("Saved "));
}

#[test]
fn appended_frames_rewrite_the_documents_one_file() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        ..AutoSave::default()
    });
    capture(&mut h);
    let [file] = files(&folder).try_into().unwrap();
    for height in [500, 700] {
        h.update(|e| {
            let document = Document::new(sniplet_core::demo_image(400, height));
            crate::capture::after(e, &document, true);
            e.load(document, "frame added");
        });
        assert_eq!(files(&folder), std::slice::from_ref(&file));
        assert_eq!(h.editor().auto_saved.as_ref(), Some(&file));
        assert_eq!(image::image_dimensions(&file).unwrap(), (400, height));
    }
}

#[test]
fn a_first_appended_frame_reserves_the_documents_file() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        ..AutoSave::default()
    });
    h.update(|e| {
        let document = Document::new(sniplet_core::demo_image(400, 300));
        crate::capture::after(e, &document, true);
        e.load(document, "frame added");
    });
    let [file] = files(&folder).try_into().unwrap();
    assert_eq!(h.editor().auto_saved.as_ref(), Some(&file));
}

#[test]
fn an_added_capture_keeps_the_open_documents_file() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: true,
        ..AutoSave::default()
    });
    capture(&mut h);
    let [file] = files(&folder).try_into().unwrap();
    h.update(|e| {
        let document = Document::new(sniplet_core::demo_image(50, 40));
        e.auto_save_capture(&document, false);
        e.add_image(document.original().clone(), "Added", false);
    });
    assert_eq!(files(&folder).len(), 2);
    assert_eq!(h.editor().auto_saved.as_ref(), Some(&file));
    assert_eq!(image::image_dimensions(&file).unwrap(), (400, 300));
}

#[test]
fn a_good_copy_saves_after_an_edit_but_not_after_a_new_document() {
    let (mut h, folder) = saving(AutoSave {
        enabled: true,
        on_capture: false,
        on_copy: true,
        ..AutoSave::default()
    });
    // The same document, edited while the copy ran.
    let mut copying = None;
    h.update(|e| copying = e.begin_copy().map(|(_, copying)| copying));
    h.click(&tool(Tool::Rectangle));
    h.drag_image((70.0, 30.0), (180.0, 120.0));
    h.update(|e| e.finish_copy(Ok(Some(())), copying.take().unwrap()));
    assert_eq!(files(&folder).len(), 1);

    // A failed copy and a superseded copy save nothing.
    for result in [Err(anyhow::anyhow!("no clipboard")), Ok(None)] {
        let mut copying = None;
        h.update(|e| copying = e.begin_copy().map(|(_, copying)| copying));
        h.update(|e| e.finish_copy(result, copying.take().unwrap()));
    }
    assert_eq!(files(&folder).len(), 1);

    // A different document loaded meanwhile.
    let mut copying = None;
    h.update(|e| copying = e.begin_copy().map(|(_, copying)| copying));
    h.update(|e| {
        e.load(Document::new(sniplet_core::demo_image(40, 30)), "Next");
        e.finish_copy(Ok(Some(())), copying.take().unwrap());
    });
    assert_eq!(files(&folder).len(), 1);
}
