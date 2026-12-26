//! The window, in the first thread. It sends the keys to the game and shows the pictures of it.

use super::keys::scancode_of;
use super::picture::Screen;
use super::settings::{Settings, Sound};
use super::setup::{Button, Choices, DOWNLOAD_PAGE, Message, Setup, Target};
use super::{Desktop, Wishes};
use crate::Options;
use rustrally::NAME;
use rustrally::archive::find_file;
use rustrally::computer::{Computer, MENU_HEIGHT, MENU_WIDTH, Mode, Window as Shown};
use rustrally::diagnostics::log;
use rustrally::menus::Menus;
use rustrally::snapshot::bmp_file;
use rustrally::system::Event;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{CursorIcon, Fullscreen, Window, WindowId};

/// What the window shows first.
pub enum Start {
    Game,
    /// `before` is what the launcher shows, `saved` what the file has: they differ by the command line.
    Launcher {
        saved: Settings,
        before: Settings,
        installed: Option<String>,
    },
    /// The files are missing and go into `folder`.
    Missing {
        folder: PathBuf,
        found: Option<PathBuf>,
        saved: Settings,
        before: Settings,
    },
}

/// From the other threads.
enum Signal {
    GameIsOver { is_error: bool },
    Installed(Result<String, String>), // what to log, or the problem
}

struct OpenWindow {
    window: Arc<Window>,
    screen: Screen,
    title_mode: Mode,
}

struct App {
    options: Options,
    wishes: Arc<Wishes>,
    messages: EventLoopProxy<Signal>,
    open: Option<OpenWindow>,
    setup: Option<Setup>,                     // the launcher, until the game starts
    setup_picture: Option<(String, Vec<u8>)>, // and what it looked like
    saved: Settings,                          // of the launcher, as in its file
    before: Settings,                         // as the launcher showed them first
    installed: Option<String>,                // to log, once there is a log
    cursor: (f64, f64),
    shown: Arc<Mutex<Shown>>,
    game: Option<Sender<Event>>, // none when the window is closed: then the game ends
    is_alt_down: bool,
    is_screenshot_wanted: bool,
    screenshots: Option<(Duration, Instant)>, // how often, and the last one
    result: Result<(), String>,
}

fn size_of_window(options: &Options) -> LogicalSize<u32> {
    let (width, height) = (MENU_WIDTH as u32, MENU_HEIGHT as u32);
    if options.is_wide { LogicalSize::new(1280, 720) } else { LogicalSize::new(width, height) }
}

/// Returns when the game is over.
pub fn run(options: Options, start: Start) -> Result<(), String> {
    let events = EventLoop::with_user_event().build().map_err(|error| error.to_string())?;
    let every = std::env::var("RUSTRALLY_SCREENSHOT_EVERY").ok().and_then(|every| every.parse().ok()).filter(|every| *every > 0);
    let here = std::env::current_dir().unwrap_or_default();
    let setup =
        |folder, found, choices| Setup { folder, found, message: Message::Nothing, can_drop: true, hovered: None, choices };
    let (setup, saved, before, installed) = match start {
        Start::Game => (None, Settings::default(), Settings::default(), None),
        Start::Launcher { saved, before, installed } => {
            (Some(setup(here, None, Some(Choices::new(before.clone())))), saved, before, installed)
        }
        Start::Missing { folder, found, saved, before } => (Some(setup(folder, found, None)), saved, before, None),
    };
    let mut app = App {
        wishes: Arc::new(Wishes { is_wide: options.is_wide.into(), has_cutout: (!options.is_solid).into(), room: 0.into() }),
        options,
        messages: events.create_proxy(),
        open: None,
        setup,
        setup_picture: None,
        saved,
        before,
        installed,
        cursor: (0.0, 0.0),
        shown: Arc::default(),
        game: None,
        is_alt_down: false,
        is_screenshot_wanted: false,
        screenshots: every.map(|every| (Duration::from_millis(every), Instant::now())),
        result: Ok(()),
    };
    events.run_app(&mut app).map_err(|error| error.to_string())?;
    app.result
}

impl App {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<OpenWindow, String> {
        let attributes = Window::default_attributes().with_title(NAME).with_inner_size(size_of_window(&self.options));
        let window = Arc::new(events.create_window(attributes).map_err(|error| error.to_string())?);
        self.wishes.set_size(window.inner_size().width, window.inner_size().height);
        let screen = Screen::new(events.owned_display_handle(), window.clone())?;
        Ok(OpenWindow { window, screen, title_mode: Mode::Menus })
    }

    fn start_game(&mut self, window: Arc<Window>) {
        let (sender, receiver) = channel();
        self.game = Some(sender);
        let (shown, wishes, messages) = (self.shown.clone(), self.wishes.clone(), self.messages.clone());
        let options = std::mem::take(&mut self.options);
        std::thread::spawn(move || {
            log("enter the game");
            let play = || Menus::new(Computer::new(Box::new(Desktop::new(&options, window, shown, wishes, receiver)))).run();
            let result = catch_unwind(AssertUnwindSafe(play));
            log("leave the game");
            let is_error = result.is_err_and(|reason| !reason.is::<super::WindowIsClosed>());
            _ = messages.send_event(Signal::GameIsOver { is_error });
        });
    }

    fn send(&self, event: Event) {
        if let Some(game) = &self.game {
            _ = game.send(event);
        }
    }

    fn press_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter if self.is_alt_down => return self.toggle_full_screen(),
            KeyCode::F9 => self.toggle_wide(),
            KeyCode::F11 => self.is_screenshot_wanted = true,
            _ => (),
        }
        if let Some(key) = scancode_of(key) {
            self.send(Event::KeyPressed(key));
        }
    }

    fn handle_key(&mut self, events: &ActiveEventLoop, event: KeyEvent, is_synthetic: bool) {
        let PhysicalKey::Code(key) = event.physical_key else { return };
        let is_down = event.state == ElementState::Pressed;
        if matches!(key, KeyCode::AltLeft | KeyCode::AltRight) {
            self.is_alt_down = is_down;
        }
        if self.setup.is_some() {
            if is_down && !event.repeat {
                self.press_setup_key(events, key);
            }
        } else if !is_down {
            if let Some(key) = scancode_of(key) {
                self.send(Event::KeyReleased(key));
            }
        } else if !event.repeat && !is_synthetic {
            self.press_key(key); // the game repeats the keys itself
        }
    }

    fn press_setup_key(&mut self, events: &ActiveEventLoop, key: KeyCode) {
        let is_working = self.is_installing();
        let is_launcher = self.setup.as_ref().is_some_and(|setup| setup.choices.is_some());
        match key {
            KeyCode::Enter if self.is_alt_down => self.toggle_full_screen(),
            KeyCode::Escape => events.exit(),
            KeyCode::F11 => {
                self.is_screenshot_wanted = true;
                self.redraw();
            }
            _ if is_working => (),
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space if is_launcher => self.play(),
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => match self.found() {
                Some(found) => self.install(found),
                None => self.choose_installer(),
            },
            KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                if let Some(choices) = self.setup.as_mut().and_then(|setup| setup.choices.as_mut()) {
                    match key {
                        KeyCode::ArrowUp | KeyCode::ArrowDown => choices.select(key == KeyCode::ArrowDown),
                        _ => choices.change(choices.selected, key == KeyCode::ArrowRight),
                    }
                    self.redraw();
                }
            }
            KeyCode::KeyC if is_launcher => self.change_files(),
            KeyCode::KeyO if is_launcher => self.open_folder(),
            KeyCode::KeyC => self.choose_installer(),
            KeyCode::KeyD => self.open_download_page(),
            _ => (),
        }
    }

    fn found(&self) -> Option<PathBuf> {
        self.setup.as_ref().and_then(|setup| setup.found.clone())
    }

    fn redraw(&self) {
        if let Some(open) = &self.open {
            open.window.request_redraw();
        }
    }

    fn is_installing(&self) -> bool {
        self.setup.as_ref().is_some_and(Setup::is_working)
    }

    fn say(&mut self, message: Message) {
        if let Some(setup) = &mut self.setup {
            setup.message = message;
        }
        self.redraw();
    }

    /// The dialog of the system waits for the player.
    fn pick_file(&self, title: &str, filter: (&str, &[&str])) -> Option<PathBuf> {
        let dialog = rfd::FileDialog::new().set_title(title).add_filter(filter.0, filter.1);
        let downloads = crate::home().map(|home| home.join("Downloads")).filter(|folder| folder.is_dir());
        let dialog = match downloads {
            Some(downloads) => dialog.set_directory(downloads),
            None => dialog,
        };
        let dialog = match &self.open {
            Some(open) => dialog.set_parent(&*open.window),
            None => dialog,
        };
        dialog.pick_file()
    }

    fn choose_installer(&mut self) {
        if !self.is_installing()
            && let Some(installer) = self.pick_file("Choose DeathRallyWin_10.exe", ("Installer", &["exe", "EXE"]))
        {
            self.install(installer);
        }
    }

    /// An installer goes into the folder of the player; ENGINE.BPA names the folder of the files.
    fn change_files(&mut self) {
        let filter = ("Installer or ENGINE.BPA", &["exe", "EXE", "bpa", "BPA"][..]);
        let Some(file) = self.pick_file("Choose DeathRallyWin_10.exe, or ENGINE.BPA of the game", filter) else { return };
        let is_installer = file.extension().is_some_and(|end| end.eq_ignore_ascii_case("exe"));
        if is_installer {
            if let Some(setup) = &mut self.setup {
                setup.folder = crate::player_folder().unwrap_or_else(|| setup.folder.clone());
            }
            return self.install(file);
        }
        let folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
        if !rustrally::archive::find_file(folder.join("ENGINE.BPA")).exists() {
            return self.say(Message::Problem(format!("There is no ENGINE.BPA in {}.", folder.display())));
        }
        if let Err(error) = std::env::set_current_dir(&folder) {
            return self.say(Message::Problem(format!("{}: {error}", folder.display())));
        }
        if let Some(setup) = &mut self.setup
            && let Some(choices) = &mut setup.choices
        {
            let settings = Settings { data: Some(folder.clone()), ..choices.settings.clone() };
            let selected = choices.selected;
            *choices = Choices::new(settings); // with the languages there
            choices.selected = selected;
            setup.folder = folder;
        }
        self.say(Message::Nothing);
    }

    /// In a thread of its own, so that the window can say so meanwhile.
    fn install(&mut self, installer: PathBuf) {
        if self.is_installing() {
            return;
        }
        let Some(setup) = &mut self.setup else { return };
        setup.message = Message::Working;
        let (folder, messages) = (setup.folder.clone(), self.messages.clone());
        std::thread::spawn(move || _ = messages.send_event(Signal::Installed(crate::install_from(&installer, &folder))));
        self.hover(); // no button is
        self.redraw();
    }

    /// With the program that the system has for it: a browser, or a window of the files.
    fn open_with_system(&mut self, what: &str) {
        let (program, arguments): (&str, &[&str]) = if cfg!(windows) {
            ("rundll32", &["url.dll,FileProtocolHandler", what])
        } else if cfg!(target_os = "macos") {
            ("open", &[what])
        } else {
            ("xdg-open", &[what])
        };
        match std::process::Command::new(program).args(arguments).spawn() {
            Ok(mut opened) => _ = std::thread::spawn(move || opened.wait()),
            Err(error) => self.say(Message::Problem(format!("{what} could not be opened ({error})."))),
        }
    }

    fn open_download_page(&mut self) {
        self.open_with_system(DOWNLOAD_PAGE);
    }

    fn open_folder(&mut self) {
        if let Some(folder) = self.setup.as_ref().map(|setup| setup.folder.display().to_string()) {
            self.open_with_system(&folder);
        }
    }

    /// What is under the cursor stands out.
    fn hover(&mut self) {
        let (Some(setup), Some(open)) = (&mut self.setup, &self.open) else { return };
        let (width, height) = open.screen.size();
        let hovered = setup.target_at(width, height, self.cursor.0, self.cursor.1);
        if hovered != setup.hovered {
            setup.hovered = hovered;
            open.window.set_cursor(if hovered.is_some() { CursorIcon::Pointer } else { CursorIcon::Default });
            open.window.request_redraw();
        }
    }

    fn click(&mut self) {
        match self.setup.as_ref().and_then(|setup| setup.hovered) {
            Some(Target::Button(Button::Download)) => self.open_download_page(),
            Some(Target::Button(Button::Choose)) => self.choose_installer(),
            Some(Target::Button(Button::Use)) => {
                if let Some(found) = self.found() {
                    self.install(found);
                }
            }
            Some(Target::Button(Button::Change)) => self.change_files(),
            Some(Target::Button(Button::OpenFolder)) => self.open_folder(),
            Some(Target::Button(Button::Play)) => self.play(),
            Some(Target::Row(row)) => {
                if let Some(choices) = self.setup.as_mut().and_then(|setup| setup.choices.as_mut()) {
                    choices.selected = row;
                    choices.change(row, true);
                }
                self.redraw();
            }
            None => (),
        }
    }

    /// The launcher shows where they are now.
    fn installed(&mut self, result: Result<String, String>) {
        match result {
            Ok(installed) => {
                self.installed = Some(installed);
                if let Some(setup) = &mut self.setup {
                    let settings = setup.choices.take().map_or_else(|| self.before.clone(), |choices| choices.settings);
                    setup.folder = std::env::current_dir().unwrap_or_else(|_| setup.folder.clone());
                    (setup.found, setup.message) = (None, Message::Nothing);
                    setup.choices = Some(Choices::new(Settings { data: None, ..settings }));
                }
                self.hover();
                self.redraw();
            }
            Err(problem) => self.say(Message::Problem(problem)),
        }
    }

    /// Keeps what the player changed in the launcher, and starts the game with it.
    fn play(&mut self) {
        let Some(Setup { choices: Some(choices), .. }) = self.setup.take() else { return };
        self.setup_picture = None;
        let settings = choices.settings;
        let kept = settings.changes(&self.before, &self.saved);
        let saving = crate::player_folder().map(|folder| kept.save(&folder));
        self.options.is_wide = settings.is_wide;
        self.options.is_solid = !settings.has_cutout;
        self.wishes.has_cutout.store(settings.has_cutout, Ordering::Relaxed);
        self.options.is_silent = settings.sound == Sound::Off;
        self.options.has_no_effects = settings.sound == Sound::MusicOnly;
        self.options.language = settings.language.clone();
        if settings.is_wide != self.wishes.is_wide.load(Ordering::Relaxed) {
            self.toggle_wide();
        }
        crate::prepare(&self.options, self.installed.take());
        if let Some(open) = &self.open {
            log(&open.screen.card);
        }
        if let Some(Err(error)) = saving {
            log(&format!("ERROR the settings of the launcher: {error}"));
        }
        if let Some(open) = &self.open {
            open.window.set_cursor(CursorIcon::Default);
            let window = open.window.clone();
            self.start_game(window);
        }
    }

    /// A window gets the shape for it.
    fn toggle_wide(&self) {
        let is_wide = !self.wishes.is_wide.fetch_xor(true, Ordering::Relaxed);
        if let Some(OpenWindow { window, .. }) = &self.open
            && window.fullscreen().is_none()
            && !window.is_maximized()
        {
            let height = window.inner_size().height;
            let width = if is_wide { height * 16 / 9 } else { height * 4 / 3 };
            _ = window.request_inner_size(PhysicalSize::new(width, height));
        }
    }

    fn toggle_full_screen(&self) {
        if let Some(OpenWindow { window, .. }) = &self.open {
            let is_full = window.fullscreen().is_none();
            window.set_fullscreen(is_full.then_some(Fullscreen::Borderless(None)));
            window.set_cursor_visible(!is_full);
        }
    }

    /// Wanted by the player or by RUSTRALLY_SCREENSHOT_EVERY.
    fn is_screenshot_due(&mut self) -> bool {
        if let Some((every, last)) = &mut self.screenshots
            && last.elapsed() >= *every
        {
            *last = Instant::now();
            self.is_screenshot_wanted = true;
        }
        std::mem::take(&mut self.is_screenshot_wanted)
    }

    fn draw(&mut self) {
        if self.setup.is_some() {
            let is_screenshot_due = self.is_screenshot_due();
            let (Some(setup), Some(OpenWindow { window, screen, .. })) = (&self.setup, &mut self.open) else { return };
            let (width, height) = screen.size();
            let look = setup.look(width, height);
            if self.setup_picture.as_ref().is_none_or(|(old, _)| *old != look) {
                self.setup_picture = Some((look, setup.draw(width, height)));
            }
            let Some((_, points)) = &self.setup_picture else { return };
            window.pre_present_notify();
            screen.show_points(points, width, height);
            if is_screenshot_due {
                save_screenshot(
                    &points.chunks_exact(4).map(|point| [point[0], point[1], point[2]]).collect::<Vec<_>>(),
                    width as usize,
                );
            }
            return;
        }
        let is_screenshot_due = self.is_screenshot_due();
        let Some(OpenWindow { window, screen, title_mode }) = &mut self.open else { return };
        let shown = self.shown.lock().unwrap().clone();
        if *title_mode != shown.mode {
            *title_mode = shown.mode;
            window.set_title(&if shown.mode == Mode::Race { format!("{NAME} RACE") } else { NAME.into() });
        }
        window.pre_present_notify();
        screen.show(&shown, self.wishes.is_wide.load(Ordering::Relaxed));
        if is_screenshot_due && let Some((picture, width)) = screen.screenshot(&shown) {
            save_screenshot(&picture, width);
        }
    }
}

/// DR-0000.BMP, DR-0001.BMP and so on.
fn save_screenshot(picture: &[[u8; 3]], width: usize) {
    let Some(name) = (0..10000).map(|number| format!("DR-{number:04}.BMP")).find(|name| !find_file(name).exists()) else {
        return;
    };
    match std::fs::write(&name, bmp_file(picture, width)) {
        Ok(()) => log(&format!("screenshot: {name}")),
        Err(error) => log(&format!("ERROR {name}: {error}")),
    }
}

/// Wayland gives no dropped files to the window.
fn takes_dropped_files(window: &Window) -> bool {
    !matches!(window.window_handle().map(|handle| handle.as_raw()), Ok(RawWindowHandle::Wayland(_)))
}

impl ApplicationHandler<Signal> for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.open.is_some() {
            return;
        }
        match self.open(events) {
            Ok(open) => {
                match &mut self.setup {
                    Some(setup) => {
                        setup.can_drop = takes_dropped_files(&open.window);
                        open.window.request_redraw();
                    }
                    None => self.start_game(open.window.clone()),
                }
                self.open = Some(open);
            }
            Err(error) => {
                self.result = Err(format!("no window: {error}"));
                events.exit();
            }
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, signal: Signal) {
        match signal {
            Signal::GameIsOver { is_error } => {
                if is_error {
                    self.result = Err("the game has stopped, see the folder logs".into());
                }
                events.exit();
            }
            Signal::Installed(result) => self.installed(result),
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                log("the window is closed");
                if self.game.take().is_none() {
                    events.exit(); // it does not even end
                }
            }
            WindowEvent::Focused(has_focus) => {
                log(&format!("focus: {has_focus}"));
                if !has_focus {
                    self.is_alt_down = false;
                    self.send(Event::FocusLost);
                }
            }
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => self.handle_key(events, event, is_synthetic),
            WindowEvent::Resized(size) => {
                self.wishes.set_size(size.width, size.height);
                if let Some(open) = &mut self.open {
                    open.screen.resize(size);
                    open.window.request_redraw();
                }
                self.hover();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x, position.y);
                self.hover();
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.click(),
            WindowEvent::DroppedFile(installer) => self.install(installer),
            WindowEvent::RedrawRequested => self.draw(),
            _ => (),
        }
    }
}
