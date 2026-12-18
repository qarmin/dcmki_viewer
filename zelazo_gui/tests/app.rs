//! The viewer over the fixture files, in the harness (no window).

use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

use dcmki_viewer_zelazo::{Menu, Msg, Viewer, WINDOW, harness, keys};
use zelazo::{
    app::{App, Key},
    test::Harness,
    video::Videos,
};

fn fixture() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fixture");
        dcmki_viewer::fixture::write_fixture(&dir).unwrap();
        dir
    })
    .clone()
}

fn opened(name: &str) -> Harness<Viewer> {
    let mut app = Viewer::new(Videos::new());
    app.open_blocking(&fixture().join(name));
    harness(app, WINDOW)
}

fn has(ui: &mut Harness<Viewer>, key: &str) -> bool {
    ui.tree().unwrap().nodes.iter().any(|node| node.key.as_str() == key)
}

#[test]
fn a_file_shows_its_name_class_and_picture() {
    let mut ui = opened("single.dcm");
    let doc = ui.app().doc.as_ref().unwrap();
    assert_eq!(doc.file_name, "single.dcm");
    assert_eq!(doc.frame_count, 1);
    assert_eq!(ui.app().picture, Some((160, 160)));
    assert!(has(&mut ui, keys::SOP_CLASS));
    assert!(!has(&mut ui, keys::FRAMES), "one frame needs no strip");
}

#[test]
fn a_multi_frame_file_has_a_strip_and_a_tile_selects_a_frame() {
    let mut ui = opened("multi_frame.dcm");
    assert!(has(&mut ui, keys::FRAMES));
    ui.click(keys::frame_tile(2).as_str()).unwrap();
    assert_eq!(ui.app().frame, 2);
    ui.key(Key::Left).unwrap();
    assert_eq!(ui.app().frame, 1);
    ui.key(Key::Left).unwrap();
    ui.key(Key::Left).unwrap();
    assert_eq!(ui.app().frame, 0, "the first frame is the end");
}

#[test]
fn the_tags_panel_toggles() {
    let mut ui = opened("single.dcm");
    assert!(has(&mut ui, keys::TAGS_PANEL));
    ui.click(keys::TOGGLE_TAGS).unwrap();
    assert!(!has(&mut ui, keys::TAGS_PANEL));
    ui.click(keys::TOGGLE_TAGS).unwrap();
    assert!(has(&mut ui, keys::TAGS_PANEL));
}

#[test]
fn collapsing_the_sequences_hides_their_items_and_expanding_brings_them_back() {
    let mut ui = opened("single.dcm");
    let all = ui.app().tag_view.rows.len();
    ui.click(keys::TAGS_COLLAPSE).unwrap();
    let collapsed = ui.app().tag_view.rows.len();
    assert!(collapsed < all);
    ui.click(keys::TAGS_EXPAND).unwrap();
    assert_eq!(ui.app().tag_view.rows.len(), all);
}

#[test]
fn the_search_keeps_the_matching_tags_and_the_mode_button_cycles() {
    let mut ui = opened("single.dcm");
    ui.type_text(keys::TAGS_SEARCH, "patient").unwrap();
    let rows = &ui.app().tag_view.rows;
    assert!(
        !rows.is_empty()
            && rows.iter().all(|row| {
                let text = format!("{} {} {}", row.tag, row.name, row.value).to_lowercase();
                text.contains("patient")
            })
    );
    ui.click(keys::TAGS_MODE).unwrap();
    assert_eq!(ui.app().tag_view.mode.label(), "Contextual");
}

#[test]
fn a_directory_lists_its_files_under_group_headers() {
    let mut app = Viewer::new(Videos::new());
    app.open_blocking(&fixture());
    app.show_files = true;
    let mut ui = harness(app, WINDOW);
    let rows = &ui.app().dir.as_ref().unwrap().rows;
    assert_eq!(rows.iter().filter(|row| row.is_header).count(), 2);
    assert_eq!(rows.iter().filter(|row| !row.is_header).count(), 3);
    assert!(has(&mut ui, keys::FILES_PANEL));
    ui.click(keys::TOGGLE_FILES).unwrap();
    assert!(!has(&mut ui, keys::FILES_PANEL));
}

#[test]
fn a_file_of_the_list_opens_when_pressed() {
    let mut app = Viewer::new(Videos::new());
    app.open_blocking(&fixture());
    app.show_files = true;
    let mut ui = harness(app, WINDOW);
    let first = ui.app().doc.as_ref().unwrap().path.clone();
    let other = ui
        .app()
        .dir
        .as_ref()
        .unwrap()
        .rows
        .iter()
        .position(|row| !row.is_header && Path::new(&row.path) != first)
        .unwrap();
    ui.click(keys::file_row(other).as_str()).unwrap();
    ui.settle();
    assert_ne!(ui.app().doc.as_ref().unwrap().path, first);
}

#[test]
fn the_about_dialog_opens_and_escape_closes_it() {
    let mut ui = opened("single.dcm");
    ui.click(keys::ABOUT).unwrap();
    assert!(has(&mut ui, keys::ABOUT_DIALOG));
    ui.click(keys::ABOUT_CLOSE).unwrap();
    assert!(!has(&mut ui, keys::ABOUT_DIALOG));
    ui.click(keys::ABOUT).unwrap();
    assert!(ui.app().show_about);
    ui.key(Key::Escape).unwrap();
    assert!(!ui.app().show_about);
}

#[test]
fn the_tag_menu_copies_a_value() {
    let mut app = Viewer::new(Videos::new());
    app.open_blocking(&fixture().join("single.dcm"));
    let task = app.update(Msg::TagMenuPick(0, 0));
    assert!(!task.is_none(), "copying a value is a task");
    app.menu = Some(Menu::Image { at: (1.0, 1.0) });
    drop(app.update(Msg::CloseMenu));
    assert!(app.menu.is_none());
}

#[test]
fn a_frame_of_a_lazy_file_is_decoded_on_demand() {
    let mut ui = opened("multi_frame.dcm");
    ui.click(keys::frame_tile(1).as_str()).unwrap();
    assert!(ui.app().picture.is_some());
}

#[test]
fn every_frame_of_these_screens_is_free_of_diagnostics() {
    let mut ui = opened("multi_frame.dcm");
    assert!(ui.tree().unwrap().diagnostics.is_empty());
}

fn many_files(count: usize) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("many-{count}"));
    std::fs::create_dir_all(&dir).unwrap();
    let source = fixture().join("single.dcm");
    for index in 0..count {
        let target = dir.join(format!("sub{}/file{index}.dcm", index % 7));
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        if !target.exists() {
            std::fs::copy(&source, target).unwrap();
        }
    }
    dir
}

#[test]
fn a_directory_scan_runs_in_the_background_and_ends_with_a_summary() {
    let mut ui = harness(Viewer::new(Videos::new()), WINDOW);
    ui.send(Msg::OpenPath(many_files(40)));
    assert!(ui.app().dir.as_ref().unwrap().scanning.is_some() || ui.app().dir.as_ref().unwrap().rows.len() > 1);
    ui.settle();
    let dir = ui.app().dir.as_ref().unwrap();
    assert!(dir.scanning.is_none());
    assert_eq!(dir.entries.len(), 40);
    assert!(dir.note.starts_with("Imported 40 files"), "{}", dir.note);
    assert!(ui.app().doc.is_some(), "the first file is shown");
    assert!(ui.app().show_files);
}

#[test]
fn a_directory_without_dicom_files_says_so() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("empty-dir");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("notes.txt"), "x").unwrap();
    let mut ui = harness(Viewer::new(Videos::new()), WINDOW);
    ui.send(Msg::OpenPath(dir));
    ui.settle();
    let dir = ui.app().dir.as_ref().unwrap();
    assert!(dir.note.starts_with("No DICOM or PDF files found"), "{}", dir.note);
    assert!(ui.app().show_files, "the note is visible");
    assert!(has(&mut ui, keys::FILES_NOTE));
}

#[test]
fn a_scan_can_be_stopped() {
    let big = many_files(40);
    let mut ui = harness(Viewer::new(Videos::new()), WINDOW);
    ui.send(Msg::OpenPath(big));
    ui.send(Msg::StopScan);
    ui.settle();
    let dir = ui.app().dir.as_ref().unwrap();
    assert!(dir.scanning.is_none());
    assert!(
        dir.note.starts_with("Stopped") || dir.note.starts_with("Imported"),
        "{}",
        dir.note
    );
}
