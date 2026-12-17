#![windows_subsystem = "windows"]

use fltk::{
    app, button,
    dialog::{self, NativeFileChooser, NativeFileChooserType},
    draw,
    enums::{Align, Color, Event, Font, FrameType, Shortcut},
    frame, group, input, menu,
    prelude::*,
    text, window,
};
use std::{
    cell::Cell,
    env, fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Clone, Copy)]
pub enum Message {
    New,
    Open,
    Save,
    SaveAs,
    PageSetup,
    Print,
    Quit,
    Undo,
    Cut,
    Copy,
    Paste,
    Delete,
    Find,
    Replace,
    GoTo,
    SelectAll,
    TimeDate,
    WordWrapToggle,
    FontSetup,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    StatusBarToggle,
    ViewHelp,
    About,
    Changed,
}

#[derive(Default)]
struct Document {
    filepath: Option<PathBuf>,
    dirty: bool,
}

impl Document {
    fn title(&self) -> String {
        let name = self
            .filepath
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".to_string());
        let dirty_marker = if self.dirty { "*" } else { "" };
        format!("{}{} - {}", dirty_marker, name, env!("CARGO_PKG_NAME"))
    }

    fn open(&mut self, path: &Path) -> std::io::Result<String> {
        let contents = fs::read_to_string(path)?;
        self.filepath = Some(path.to_path_buf());
        self.dirty = false;
        Ok(contents)
    }

    fn save_as(&mut self, path: &Path, contents: &str) -> std::io::Result<()> {
        fs::write(path, contents)?;
        self.filepath = Some(path.to_path_buf());
        self.dirty = false;
        Ok(())
    }

    fn save(&mut self, contents: &str) -> std::io::Result<()> {
        let path = self.filepath.clone().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "document has no file path",
            )
        })?;
        self.save_as(&path, contents)
    }

    fn mark_dirty(&mut self) -> bool {
        if self.dirty {
            false
        } else {
            self.dirty = true;
            true
        }
    }
}

struct NotepadState {
    doc: Document,
    word_wrap: bool,
    show_status_bar: bool,
    zoom_level: i32,
    font_name: String,
    font: Font,
}

// --- Windows Theme Checking & Application ---

fn is_dark_mode() -> bool {
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Ok(output) = std::process::Command::new("reg")
            .args([
                "query",
                "HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            // If the registry key returns '0x0', light mode is disabled (it's dark mode)
            return stdout.contains("0x0");
        }
    }
    false
}

fn apply_theme(status_bar: &mut frame::Frame) -> bool {
    let is_dark = is_dark_mode();

    app::set_scheme(app::Scheme::Gtk);

    if is_dark {
        app::background(45, 45, 45);
        app::background2(30, 30, 30);
        app::foreground(240, 240, 240);

        status_bar.set_color(Color::from_hex(0x252525));
        status_bar.set_label_color(Color::from_hex(0xe0e0e0));
    } else {
        app::background(240, 240, 240);
        app::background2(255, 255, 255);
        app::foreground(0, 0, 0);

        status_bar.set_color(Color::from_hex(0xf0f0f0));
        status_bar.set_label_color(Color::Black);
    }

    is_dark
}

#[cfg(target_os = "windows")]
fn set_titlebar_dark_mode(wind: &window::Window, dark: bool) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};

    // Retrieve the native Windows HWND handle from the FLTK window
    let raw_handle = wind.raw_handle();
    let hwnd = raw_handle as HWND;
    let use_dark_mode: i32 = if dark { 1 } else { 0 };

    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE (Attribute 20) frames the window in Dark Mode on Win 11
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &use_dark_mode as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

// --- File Handling Functions ---

fn find_next_range(text: &str, term: &str, start: usize) -> Option<(usize, usize)> {
    if term.is_empty() {
        return None;
    }
    let mut start = start.min(text.len());
    while start < text.len() && !text.is_char_boundary(start) {
        start += 1;
    }
    text.get(start..)?.find(term).map(|idx| {
        let match_start = start + idx;
        (match_start, match_start + term.len())
    })
}

fn should_mark_dirty(inserted: i32, deleted: i32, suppressed: bool) -> bool {
    !suppressed && (inserted != 0 || deleted != 0)
}

fn with_suppressed_changes<R>(suppress: &Cell<bool>, f: impl FnOnce() -> R) -> R {
    let previous = suppress.replace(true);
    let result = f();
    suppress.set(previous);
    result
}

fn replace_buffer_text(buf: &mut text::TextBuffer, contents: &str, suppress: &Cell<bool>) {
    with_suppressed_changes(suppress, || buf.set_text(contents));
}

fn update_title(state: &NotepadState, wind: &mut window::Window) {
    wind.set_label(&state.doc.title());
}

fn open_path(
    path: &Path,
    state: &mut NotepadState,
    buf: &mut text::TextBuffer,
    wind: &mut window::Window,
    suppress: &Cell<bool>,
) -> bool {
    match state.doc.open(path) {
        Ok(contents) => {
            replace_buffer_text(buf, &contents, suppress);
            update_title(state, wind);
            true
        }
        Err(err) => {
            dialog::message_default(&format!("Could not open {}: {}", path.display(), err));
            false
        }
    }
}

fn save_as_file(
    state: &mut NotepadState,
    buf: &text::TextBuffer,
    wind: &mut window::Window,
) -> bool {
    let mut dlg = NativeFileChooser::new(NativeFileChooserType::BrowseSaveFile);
    dlg.set_filter("Text files\t*.txt\nAll files\t*.*");
    dlg.show();
    let path = dlg.filename();

    if path.as_os_str().is_empty() {
        return false;
    }

    match state.doc.save_as(&path, &buf.text()) {
        Ok(()) => {
            update_title(state, wind);
            true
        }
        Err(err) => {
            dialog::message_default(&format!("Could not save {}: {}", path.display(), err));
            false
        }
    }
}

fn save_file(state: &mut NotepadState, buf: &text::TextBuffer, wind: &mut window::Window) -> bool {
    if state.doc.filepath.is_some() {
        match state.doc.save(&buf.text()) {
            Ok(()) => {
                update_title(state, wind);
                true
            }
            Err(err) => {
                let path = state
                    .doc
                    .filepath
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default();
                dialog::message_default(&format!("Could not save {}: {}", path, err));
                false
            }
        }
    } else {
        save_as_file(state, buf, wind)
    }
}

fn prompt_unsaved(
    state: &mut NotepadState,
    buf: &text::TextBuffer,
    wind: &mut window::Window,
) -> bool {
    if state.doc.dirty {
        match dialog::choice2_default(
            "You have unsaved changes. Save before closing?",
            "Yes",
            "No",
            "Cancel",
        ) {
            Some(0) => save_file(state, buf, wind),
            Some(1) => true,
            _ => false,
        }
    } else {
        true
    }
}

// --- Dialog Implementations ---

fn show_font_dialog(current_font_name: &str, current_size: i32) -> Option<(String, Font, i32)> {
    let mut win = window::Window::default()
        .with_size(400, 180)
        .with_label("Font Setup");
    win.make_modal(true);
    let mut flex = group::Flex::default_fill().column();
    flex.set_margin(15);
    flex.set_pad(15);

    let mut r1 = group::Flex::default().row();
    r1.set_pad(10);

    let mut lbl_font = frame::Frame::default().with_label("Font:");
    lbl_font.set_align(Align::Left | Align::Inside);
    r1.fixed(&lbl_font, 40);

    let mut choice = menu::Choice::default();
    let fonts = app::fonts();
    let mut selected_idx = 0;

    for (i, f) in fonts.iter().enumerate() {
        choice.add_choice(&f.replace("|", "\\|").replace("/", "\\/"));
        if f == current_font_name {
            selected_idx = i as i32;
        }
    }
    choice.set_value(selected_idx);

    let mut lbl_size = frame::Frame::default().with_label("Size:");
    lbl_size.set_align(Align::Right | Align::Inside);
    r1.fixed(&lbl_size, 40);

    let mut size_inp = input::IntInput::default();
    size_inp.set_value(&current_size.to_string());
    r1.fixed(&size_inp, 50);
    r1.end();
    flex.fixed(&r1, 30);

    let mut r2 = group::Flex::default().row();
    r2.set_pad(10);
    let _spacer = frame::Frame::default();
    let mut ok = button::Button::default().with_label("OK");
    r2.fixed(&ok, 80);
    let mut cancel = button::Button::default().with_label("Cancel");
    r2.fixed(&cancel, 80);
    r2.end();
    flex.fixed(&r2, 30);

    flex.end();
    win.end();
    win.show();

    #[cfg(target_os = "windows")]
    set_titlebar_dark_mode(&win, is_dark_mode());

    let (s, r) = app::channel::<bool>();
    ok.set_callback(move |_| s.send(true));
    cancel.set_callback(move |_| s.send(false));

    while win.shown() {
        app::wait();
        if let Some(res) = r.recv() {
            if res {
                let sz = size_inp.value().parse::<i32>().unwrap_or(current_size);
                let sel = choice.value();
                if sel >= 0 && sel < fonts.len() as i32 {
                    let name = fonts[sel as usize].clone();
                    let font = Font::by_name(&name);
                    win.hide();
                    return Some((name, font, sz));
                }
            }
            win.hide();
            return None;
        }
    }
    None
}

fn show_page_setup_dialog() {
    let mut win = window::Window::default()
        .with_size(350, 180)
        .with_label("Page Setup");
    win.make_modal(true);
    let mut flex = group::Flex::default_fill().column();
    flex.set_margin(15);
    flex.set_pad(15);

    let mut r1 = group::Flex::default().row();
    r1.set_pad(10);
    let mut lbl_paper = frame::Frame::default().with_label("Paper:");
    lbl_paper.set_align(Align::Left | Align::Inside);
    r1.fixed(&lbl_paper, 80);
    let mut paper = menu::Choice::default();
    paper.add_choice("Letter|A4|Legal");
    paper.set_value(0);
    r1.end();
    flex.fixed(&r1, 30);

    let mut r2 = group::Flex::default().row();
    r2.set_pad(10);
    let mut lbl_orient = frame::Frame::default().with_label("Orientation:");
    lbl_orient.set_align(Align::Left | Align::Inside);
    r2.fixed(&lbl_orient, 80);
    let mut orient = menu::Choice::default();
    orient.add_choice("Portrait|Landscape");
    orient.set_value(0);
    r2.end();
    flex.fixed(&r2, 30);

    let mut r3 = group::Flex::default().row();
    r3.set_pad(10);
    let _spacer = frame::Frame::default();
    let mut ok = button::Button::default().with_label("OK");
    r3.fixed(&ok, 80);
    let mut cancel = button::Button::default().with_label("Cancel");
    r3.fixed(&cancel, 80);
    r3.end();
    flex.fixed(&r3, 30);

    flex.end();
    win.end();
    win.show();

    #[cfg(target_os = "windows")]
    set_titlebar_dark_mode(&win, is_dark_mode());

    let (s, r) = app::channel::<bool>();
    ok.set_callback(move |_| s.send(true));
    cancel.set_callback(move |_| s.send(false));

    while win.shown() {
        app::wait();
        if let Some(res) = r.recv() {
            win.hide();
            if res {
                dialog::message_default("Page Setup configuration applied.");
            }
        }
    }
}

// --- Main Application ---

fn main() {
    let app = app::App::default();

    let mut state = NotepadState {
        doc: Document::default(),
        word_wrap: true,
        show_status_bar: true,
        zoom_level: 14,
        font_name: "Courier".to_string(),
        font: Font::Courier,
    };

    let mut wind = window::Window::default()
        .with_size(800, 600)
        .with_label(&state.doc.title());
    let mut col = group::Flex::default_fill().column();

    // Replaced SysMenuBar with standard MenuBar; looks native but correctly adheres to FLTK dark mode
    let mut menu = menu::MenuBar::default();
    col.fixed(&menu, 25);

    let mut buf = text::TextBuffer::default();
    let mut editor = text::TextEditor::default();
    editor.set_buffer(buf.clone());
    editor.set_text_font(state.font);
    editor.set_text_size(state.zoom_level);
    editor.wrap_mode(text::WrapMode::AtBounds, 0);
    editor.set_cursor_style(text::Cursor::Caret);

    let mut status_bar = frame::Frame::default().with_label(" Ready | Zoom: 100% | UTF-8 ");
    status_bar.set_frame(FrameType::FlatBox);
    status_bar.set_align(Align::Left | Align::Inside);
    col.fixed(&status_bar, 25);

    // Apply the FLTK Theme
    let is_dark = apply_theme(&mut status_bar);

    if is_dark {
        editor.set_text_color(Color::from_hex(0xe0e0e0));
        editor.set_cursor_color(Color::from_hex(0xe0e0e0));
    } else {
        editor.set_text_color(Color::Black);
        editor.set_cursor_color(Color::Black);
    }

    col.end();
    wind.end();
    wind.resizable(&editor);

    // Show window FIRST so that the HWND (raw_handle) is generated by the OS
    wind.show();

    // Set the Native Windows 11 Title Bar color
    #[cfg(target_os = "windows")]
    set_titlebar_dark_mode(&wind, is_dark);

    let (s, r) = app::channel::<Message>();

    // --- Menu Construction ---
    menu.add_emit(
        "&File/&New\t",
        Shortcut::Ctrl | 'n',
        menu::MenuFlag::Normal,
        s,
        Message::New,
    );
    menu.add_emit(
        "&File/&Open...\t",
        Shortcut::Ctrl | 'o',
        menu::MenuFlag::Normal,
        s,
        Message::Open,
    );
    menu.add_emit(
        "&File/&Save\t",
        Shortcut::Ctrl | 's',
        menu::MenuFlag::Normal,
        s,
        Message::Save,
    );
    menu.add_emit(
        "&File/Save &As...\t",
        Shortcut::Ctrl | Shortcut::Shift | 's',
        menu::MenuFlag::Normal,
        s,
        Message::SaveAs,
    );
    menu.add_emit(
        "&File/-------------",
        Shortcut::None,
        menu::MenuFlag::Inactive,
        s,
        Message::New,
    );
    menu.add_emit(
        "&File/Page Set&up...\t",
        Shortcut::None,
        menu::MenuFlag::Normal,
        s,
        Message::PageSetup,
    );
    menu.add_emit(
        "&File/&Print...\t",
        Shortcut::Ctrl | 'p',
        menu::MenuFlag::Normal,
        s,
        Message::Print,
    );
    menu.add_emit(
        "&File/-------------",
        Shortcut::None,
        menu::MenuFlag::Inactive,
        s,
        Message::New,
    );
    menu.add_emit(
        "&File/E&xit\t",
        Shortcut::Ctrl | 'q',
        menu::MenuFlag::Normal,
        s,
        Message::Quit,
    );

    menu.add_emit(
        "&Edit/&Undo\t",
        Shortcut::Ctrl | 'z',
        menu::MenuFlag::Normal,
        s,
        Message::Undo,
    );
    menu.add_emit(
        "&Edit/-------------",
        Shortcut::None,
        menu::MenuFlag::Inactive,
        s,
        Message::New,
    );
    menu.add_emit(
        "&Edit/Cu&t\t",
        Shortcut::Ctrl | 'x',
        menu::MenuFlag::Normal,
        s,
        Message::Cut,
    );
    menu.add_emit(
        "&Edit/&Copy\t",
        Shortcut::Ctrl | 'c',
        menu::MenuFlag::Normal,
        s,
        Message::Copy,
    );
    menu.add_emit(
        "&Edit/&Paste\t",
        Shortcut::Ctrl | 'v',
        menu::MenuFlag::Normal,
        s,
        Message::Paste,
    );
    menu.add_emit(
        "&Edit/De&lete\t",
        Shortcut::None,
        menu::MenuFlag::Normal,
        s,
        Message::Delete,
    );
    menu.add_emit(
        "&Edit/-------------",
        Shortcut::None,
        menu::MenuFlag::Inactive,
        s,
        Message::New,
    );
    menu.add_emit(
        "&Edit/&Find...\t",
        Shortcut::Ctrl | 'f',
        menu::MenuFlag::Normal,
        s,
        Message::Find,
    );
    menu.add_emit(
        "&Edit/&Replace...\t",
        Shortcut::Ctrl | 'h',
        menu::MenuFlag::Normal,
        s,
        Message::Replace,
    );
    menu.add_emit(
        "&Edit/&Go To...\t",
        Shortcut::Ctrl | 'g',
        menu::MenuFlag::Normal,
        s,
        Message::GoTo,
    );
    menu.add_emit(
        "&Edit/-------------",
        Shortcut::None,
        menu::MenuFlag::Inactive,
        s,
        Message::New,
    );
    menu.add_emit(
        "&Edit/Select &All\t",
        Shortcut::Ctrl | 'a',
        menu::MenuFlag::Normal,
        s,
        Message::SelectAll,
    );
    menu.add_emit(
        "&Edit/Time\\/&Date\t",
        Shortcut::None,
        menu::MenuFlag::Normal,
        s,
        Message::TimeDate,
    );

    menu.add_emit(
        "F&ormat/&Word Wrap\t",
        Shortcut::None,
        menu::MenuFlag::Toggle | menu::MenuFlag::Value,
        s,
        Message::WordWrapToggle,
    );
    menu.add_emit(
        "F&ormat/&Font...\t",
        Shortcut::None,
        menu::MenuFlag::Normal,
        s,
        Message::FontSetup,
    );

    menu.add_emit(
        "&View/&Zoom/Zoom &In\t",
        Shortcut::Ctrl | '+',
        menu::MenuFlag::Normal,
        s,
        Message::ZoomIn,
    );
    menu.add_emit(
        "&View/&Zoom/Zoom &Out\t",
        Shortcut::Ctrl | '-',
        menu::MenuFlag::Normal,
        s,
        Message::ZoomOut,
    );
    menu.add_emit(
        "&View/&Zoom/&Restore Default Zoom\t",
        Shortcut::Ctrl | '0',
        menu::MenuFlag::Normal,
        s,
        Message::ZoomReset,
    );
    menu.add_emit(
        "&View/&Status Bar\t",
        Shortcut::None,
        menu::MenuFlag::Toggle | menu::MenuFlag::Value,
        s,
        Message::StatusBarToggle,
    );

    menu.add_emit(
        "&Help/View &Help\t",
        Shortcut::None,
        menu::MenuFlag::Normal,
        s,
        Message::ViewHelp,
    );
    menu.add_emit(
        concat!("&Help/&About ", env!("CARGO_PKG_NAME")),
        Shortcut::None,
        menu::MenuFlag::Normal,
        s,
        Message::About,
    );

    let suppress_changes = Rc::new(Cell::new(false));
    buf.add_modify_callback({
        let suppress_changes = Rc::clone(&suppress_changes);
        move |_, inserted, deleted, _, _| {
            if should_mark_dirty(inserted, deleted, suppress_changes.get()) {
                s.send(Message::Changed);
            }
        }
    });

    wind.handle({
        move |_, ev| match ev {
            Event::Close => {
                s.send(Message::Quit);
                true
            }
            _ => false,
        }
    });

    if let Some(arg) = env::args().nth(1) {
        let path = PathBuf::from(arg);
        if path.exists() {
            open_path(&path, &mut state, &mut buf, &mut wind, &suppress_changes);
        }
    }

    // Application Core Loop
    while app.wait() {
        if let Some(msg) = r.recv() {
            match msg {
                Message::New => {
                    if prompt_unsaved(&mut state, &buf, &mut wind) {
                        replace_buffer_text(&mut buf, "", &suppress_changes);
                        state.doc = Document::default();
                        update_title(&state, &mut wind);
                    }
                }
                Message::Open => {
                    if prompt_unsaved(&mut state, &buf, &mut wind) {
                        let mut dlg = NativeFileChooser::new(NativeFileChooserType::BrowseFile);
                        dlg.set_filter("Text files\t*.txt\nAll files\t*.*");
                        dlg.show();
                        let path = dlg.filename();
                        if !path.as_os_str().is_empty() {
                            open_path(&path, &mut state, &mut buf, &mut wind, &suppress_changes);
                        }
                    }
                }
                Message::Save => {
                    save_file(&mut state, &buf, &mut wind);
                }
                Message::SaveAs => {
                    save_as_file(&mut state, &buf, &mut wind);
                }
                Message::PageSetup => {
                    show_page_setup_dialog();
                }
                Message::Print => {
                    let mut printer = fltk::printer::Printer::default();
                    if printer.begin_job(1).is_ok() {
                        if printer.begin_page().is_ok() {
                            let (w, h) = printer.printable_rect();
                            draw::set_font(state.font, state.zoom_level);
                            draw::draw_text2(&buf.text(), 0, 0, w, h, Align::TopLeft | Align::Wrap);
                            let _ = printer.end_page();
                        }
                        printer.end_job();
                    }
                }
                Message::Quit => {
                    if prompt_unsaved(&mut state, &buf, &mut wind) {
                        app.quit();
                    }
                }

                Message::Undo => {
                    dialog::message_default("Standard FLTK buffer undo goes here.");
                }
                Message::Cut => {
                    let sel = buf.selection_text();
                    if !sel.is_empty() {
                        app::copy(&sel);
                        buf.remove_selection();
                    }
                }
                Message::Copy => {
                    let sel = buf.selection_text();
                    if !sel.is_empty() {
                        app::copy(&sel);
                    }
                }
                Message::Paste => {
                    app::paste(&editor);
                }
                Message::Delete => {
                    buf.remove_selection();
                }
                Message::Find => {
                    if let Some(term) = dialog::input_default("Find what:", "") {
                        let text = buf.text();
                        let pos = editor.insert_position().max(0) as usize;
                        if let Some((start, end)) = find_next_range(&text, &term, pos) {
                            let start = start as i32;
                            let end = end as i32;
                            buf.select(start, end);
                            editor.set_insert_position(end);
                        } else {
                            dialog::message_default(&format!("Cannot find '{}'", term));
                        }
                    }
                }
                Message::Replace => {
                    dialog::message_default("Replace dialog goes here.");
                }
                Message::GoTo => {
                    dialog::message_default("Go To line goes here.");
                }
                Message::SelectAll => {
                    buf.select(0, buf.length());
                }
                Message::TimeDate => {
                    if let Ok(dur) = SystemTime::now().duration_since(UNIX_EPOCH) {
                        buf.insert(
                            editor.insert_position(),
                            &format!("[Unix Time: {}]", dur.as_secs()),
                        );
                    }
                }

                Message::WordWrapToggle => {
                    state.word_wrap = !state.word_wrap;
                    let mode = if state.word_wrap {
                        text::WrapMode::AtBounds
                    } else {
                        text::WrapMode::None
                    };
                    editor.wrap_mode(mode, 0);
                }
                Message::FontSetup => {
                    if let Some((new_name, new_font, new_size)) =
                        show_font_dialog(&state.font_name, state.zoom_level)
                    {
                        state.font_name = new_name;
                        state.font = new_font;
                        state.zoom_level = new_size;
                        editor.set_text_font(state.font);
                        editor.set_text_size(state.zoom_level);
                        let pct = (state.zoom_level as f32 / 14.0 * 100.0) as i32;
                        status_bar.set_label(&format!(" Ready | Zoom: {}% | UTF-8 ", pct));
                    }
                }

                Message::ZoomIn => {
                    state.zoom_level += 2;
                    editor.set_text_size(state.zoom_level);
                    let pct = (state.zoom_level as f32 / 14.0 * 100.0) as i32;
                    status_bar.set_label(&format!(" Ready | Zoom: {}% | UTF-8 ", pct));
                }
                Message::ZoomOut => {
                    if state.zoom_level > 4 {
                        state.zoom_level -= 2;
                    }
                    editor.set_text_size(state.zoom_level);
                    let pct = (state.zoom_level as f32 / 14.0 * 100.0) as i32;
                    status_bar.set_label(&format!(" Ready | Zoom: {}% | UTF-8 ", pct));
                }
                Message::ZoomReset => {
                    state.zoom_level = 14;
                    editor.set_text_size(state.zoom_level);
                    status_bar.set_label(" Ready | Zoom: 100% | UTF-8 ");
                }
                Message::StatusBarToggle => {
                    state.show_status_bar = !state.show_status_bar;
                    if state.show_status_bar {
                        status_bar.show();
                    } else {
                        status_bar.hide();
                    }
                    col.layout();
                }

                Message::ViewHelp => {
                    dialog::message_default(&format!(
                        "{} Help\n\n\
                        File: New (Ctrl+N), Open (Ctrl+O), Save (Ctrl+S), Save As (Ctrl+Shift+S), Print (Ctrl+P), Exit (Ctrl+Q).\n\
                        Edit: Cut, Copy, Paste, Delete, Find (Ctrl+F), Select All (Ctrl+A).\n\
                        Format: toggle Word Wrap and choose the editor font.\n\
                        View: zoom in, zoom out, restore default zoom, and show or hide the status bar.",
                        env!("CARGO_PKG_NAME")
                    ));
                }
                Message::About => {
                    dialog::message_default(&format!(
                        "{} v{}\nA basic Windows Notepad clone built with Rust and FLTK.",
                        env!("CARGO_PKG_NAME"),
                        env!("CARGO_PKG_VERSION")
                    ));
                }

                Message::Changed => {
                    if state.doc.mark_dirty() {
                        update_title(&state, &mut wind);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
