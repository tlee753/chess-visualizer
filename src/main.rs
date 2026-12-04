#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod pgn;
mod screenshot;
mod style;

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use iced::keyboard::{self, Key, key::Named};
use iced::widget::{
    button, center, column, container, mouse_area, opaque, radio, responsive, row, scrollable,
    space, stack, svg, text,
};
use iced::widget::scrollable::RelativeOffset;
use iced::widget::{operation, selector};
use iced::window;
use iced::{Center, Color, Element, Fill, Length, Rectangle, Right, Size, Subscription, Task, Theme};
use shakmaty::{Board, Color as PieceColor, File, Rank, Role, Square};

use analysis::{Heatmap, Side};
use pgn::Game;

const GITHUB_URL: &str = "https://github.com/tlee753/chess-visualizer";
const WEBSITE_URL: &str = "http://tlee753.com/";

/// "3.0" from Cargo's "3.0.0".
const VERSION: &str = concat!(env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR"));
const BOARD_ID: &str = "board";
const GAME_LIST_ID: &str = "game-list";
const LIST_ROWS: f32 = 8.0;
const LIST_ROW_HEIGHT: f32 = 30.0;
const LIST_ROW_GAP: f32 = 2.0;
const SIDEBAR_PADDING: f32 = 10.0;
const SIDEBAR_SPACING: f32 = 8.0;
/// Extra room between the file, move and heat map sections.
const SECTION_GAP: f32 = 8.0;
const BOARD_PADDING: f32 = 10.0;
const SIDEBAR_MIN_WIDTH: f32 = 520.0;
const MIN_BOARD_SIZE: f32 = 160.0;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Chess Visualizer")
        .theme(App::theme)
        .subscription(App::subscription)
        .window_size(Size::new(1600.0, 900.0))
        .font(style::LEXEND_BYTES)
        .default_font(style::LEXEND)
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dialog {
    About,
    Instructions,
    Shortcuts,
}

#[derive(Debug, Clone)]
enum Message {
    OpenFile,
    OpenFolder,
    /// A file picker closed: the chosen file, or `None` if cancelled.
    FilePicked(Option<PathBuf>),
    FolderPicked(Option<PathBuf>),
    SelectGame(PathBuf),
    RestartGame,
    PreviousMove,
    NextMove,
    JumpToEnd,
    SideSelected(Side),
    ToggleDarkMode,
    ToggleColorblind,
    ToggleFullscreen,
    ShowDialog(Dialog),
    CloseDialog,
    OpenUrl(&'static str),
    Screenshot,
    ScreenshotTaken(window::Screenshot, Option<Rectangle>),
}

struct App {
    /// The open game's file.
    game_path: Option<PathBuf>,
    game: Option<Game>,
    /// The folder being browsed and the `.pgn` files in it.
    folder: Option<PathBuf>,
    games: Vec<PathBuf>,
    status: String,
    side: Side,
    dark_mode: bool,
    /// Cyan/pink heat map instead of green/red.
    colorblind: bool,
    fullscreen: bool,
    dialog: Option<Dialog>,
    /// A file or folder picker is open; further Open requests are ignored.
    picking: bool,
}

impl App {
    fn new() -> Self {
        Self {
            game_path: None,
            game: None,
            folder: None,
            games: Vec::new(),
            status: "No game imported".into(),
            side: Side::Both,
            dark_mode: true,
            colorblind: false,
            fullscreen: false,
            dialog: None,
            picking: false,
        }
    }

    fn heat_colors(&self) -> &'static style::HeatColors {
        if self.colorblind { &style::NEON } else { &style::CLASSIC }
    }

    fn theme(&self) -> Theme {
        if self.dark_mode { style::DARK.clone() } else { style::LIGHT.clone() }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // The pickers run as sheets and report back by message. A blocking
            // picker would spin a nested macOS event loop inside `update`, and
            // events arriving meanwhile made winit abort.
            Message::OpenFile if !self.picking => {
                self.picking = true;
                let picker = self
                    .dialog_start()
                    .set_title("Open PGN File")
                    .add_filter("PGN", &["pgn"])
                    .pick_file();
                return Task::perform(picker, |file| {
                    Message::FilePicked(file.map(|f| f.path().to_path_buf()))
                });
            }
            Message::OpenFolder if !self.picking => {
                self.picking = true;
                let picker = self.dialog_start().set_title("Open Folder").pick_folder();
                return Task::perform(picker, |folder| {
                    Message::FolderPicked(folder.map(|f| f.path().to_path_buf()))
                });
            }
            Message::OpenFile | Message::OpenFolder => {}
            Message::FilePicked(file) => {
                self.picking = false;
                if let Some(path) = file {
                    self.import_game(&path);
                    return self.scroll_to_game();
                }
            }
            Message::FolderPicked(folder) => {
                self.picking = false;
                if let Some(folder) = folder {
                    self.open_folder(&folder);
                    let name = folder.file_name().unwrap_or_default().to_string_lossy();
                    self.status = format!("Opened {name}: {} games", self.games.len());
                    return operation::snap_to(GAME_LIST_ID, RelativeOffset::START);
                }
            }
            Message::SelectGame(path) => self.import_game(&path),
            Message::RestartGame => self.step_game(Game::restart),
            Message::PreviousMove => self.step_game(Game::back),
            Message::NextMove => self.step_game(Game::forward),
            Message::JumpToEnd => self.step_game(Game::end),
            Message::SideSelected(side) => self.side = side,
            Message::ToggleDarkMode => self.dark_mode = !self.dark_mode,
            Message::ToggleColorblind => self.colorblind = !self.colorblind,
            Message::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                let mode = if self.fullscreen {
                    window::Mode::Fullscreen
                } else {
                    window::Mode::Windowed
                };
                return window::latest().and_then(move |id| window::set_mode(id, mode));
            }
            Message::ShowDialog(dialog) => self.dialog = Some(dialog),
            Message::CloseDialog => self.dialog = None,
            Message::OpenUrl(url) => {
                let _ = open::that_detached(url);
            }
            Message::Screenshot => {
                if self.dialog.is_some() {
                    return Task::none();
                }
                return selector::find(selector::id(BOARD_ID)).then(|target| {
                    let bounds = target.map(|t| t.bounds());
                    window::latest()
                        .and_then(window::screenshot)
                        .map(move |shot| Message::ScreenshotTaken(shot, bounds))
                });
            }
            Message::ScreenshotTaken(shot, bounds) => {
                self.status = match bounds
                    .ok_or_else(|| "Could not find the board".to_string())
                    .and_then(|b| screenshot::save(&shot, b, self.screenshot_name().as_deref()))
                {
                    Ok(path) => format!(
                        "Saved {} next to the program",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ),
                    Err(e) => format!("Screenshot failed: {e}"),
                };
            }
        }
        Task::none()
    }

    /// Scrolls the game list so the open game is in view.
    fn scroll_to_game(&self) -> Task<Message> {
        let Some(index) = self.games.iter().position(|p| Some(p) == self.game_path.as_ref()) else {
            return Task::none();
        };
        let y = index as f32 / (self.games.len().max(2) - 1) as f32;
        operation::snap_to(GAME_LIST_ID, RelativeOffset { x: None, y: Some(y) })
    }

    /// A file dialog that starts in the folder being browsed.
    fn dialog_start(&self) -> rfd::AsyncFileDialog {
        let dialog = rfd::AsyncFileDialog::new();
        match &self.folder {
            Some(folder) => dialog.set_directory(folder),
            None => dialog,
        }
    }

    /// Lists the `.pgn` files in `folder`, sorted by name.
    fn open_folder(&mut self, folder: &Path) {
        let mut games: Vec<PathBuf> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file()
                    && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("pgn"))
            })
            .collect();
        games.sort_by_key(|path| path.file_name().map(|n| n.to_string_lossy().to_lowercase()));
        self.games = games;
        self.folder = Some(folder.to_path_buf());
    }

    fn import_game(&mut self, path: &Path) {
        let result = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| Game::parse(&text));

        match result {
            Ok(game) => {
                let file_name = path.file_name().unwrap_or_default().to_string_lossy();
                self.status = format!("Imported {file_name}");
                self.game_path = Some(path.to_path_buf());
                self.game = Some(game);
                if let Some(folder) = path.parent()
                    && self.folder.as_deref() != Some(folder)
                {
                    self.open_folder(folder);
                }
            }
            Err(e) => {
                let file_name = path.file_name().unwrap_or_default().to_string_lossy();
                self.status = format!("Could not import {file_name}: {e}");
            }
        }
    }

    /// `<game>-ply-<n>` while showing a position from the imported game.
    fn screenshot_name(&self) -> Option<String> {
        let game = self.game.as_ref()?;
        let name = self
            .game_path
            .as_deref()
            .and_then(Path::file_stem)
            .map_or("game".into(), |stem| stem.to_string_lossy());
        Some(format!("{name}-ply-{}", game.progress().0))
    }

    fn step_game(&mut self, step: fn(&mut Game)) {
        if let Some(game) = &mut self.game {
            step(game);
        }
    }

    /// The imported game's current position, or the starting position.
    fn board(&self) -> Board {
        self.game.as_ref().map_or_else(Board::new, |game| game.board().clone())
    }

    fn subscription(&self) -> Subscription<Message> {
        // `listen` only yields keys no widget captured, so typing in a text
        // field never triggers a shortcut.
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, modifiers, .. }
                if !modifiers.command() && !modifiers.alt() =>
            {
                shortcut(key)
            }
            _ => None,
        })
    }

    fn view(&self) -> Element<'_, Message> {
        let board = self.board();
        let heatmap = Heatmap::new(&board);

        // The board takes the full height first; the sidebar gets what's left,
        // but never less than its minimum width.
        let content = responsive(move |size| {
            let side = (size.height - 2.0 * BOARD_PADDING)
                .min(size.width - SIDEBAR_MIN_WIDTH - 2.0 * BOARD_PADDING)
                .max(MIN_BOARD_SIZE);
            let square = ((side - 9.0 * style::SQUARE_GAP) / 8.0).floor();
            row![
                self.sidebar(&heatmap),
                container(board_view(&board, &heatmap, self.side, self.heat_colors(), square)).padding(BOARD_PADDING),
            ]
            .into()
        });

        // Inset the toolbar like the sidebar and board, so the window margin,
        // the gap under the toolbar and the content edges all match.
        let toolbar = container(self.toolbar()).padding(iced::Padding {
            top: BOARD_PADDING,
            right: BOARD_PADDING,
            bottom: 0.0,
            left: SIDEBAR_PADDING,
        });
        let page = container(column![toolbar, content].spacing(8)).padding(8);

        match self.dialog {
            None => page.into(),
            Some(dialog) => stack![page, modal(dialog)].into(),
        }
    }

    fn toolbar(&self) -> Element<'_, Message> {
        let item = |label: &'static str, message: Message| {
            button(text(label).size(13))
                .padding([6, 10])
                .style(style::link_button)
                .on_press(message)
        };
        container(
            row![
                item("Open File", Message::OpenFile),
                item("Open Folder", Message::OpenFolder),
                item(
                    if self.fullscreen { "Exit Full Screen" } else { "Full Screen" },
                    Message::ToggleFullscreen
                ),
                item(
                    if self.dark_mode { "Light Mode" } else { "Dark Mode" },
                    Message::ToggleDarkMode
                ),
                item(
                    if self.colorblind { "Standard Colors" } else { "Colorblind Mode" },
                    Message::ToggleColorblind
                ),
                space::horizontal(),
                item("Instructions", Message::ShowDialog(Dialog::Instructions)),
                item("Keyboard Shortcuts", Message::ShowDialog(Dialog::Shortcuts)),
                item("About", Message::ShowDialog(Dialog::About)),
            ]
            .spacing(2),
        )
        .padding(4)
        .width(Fill)
        .style(style::toolbar)
        .into()
    }

    /// The `.pgn` files in the current folder; fills the sidebar's spare height.
    fn game_list(&self) -> Element<'_, Message> {
        let heading = self.folder.as_deref().map_or_else(
            || "Games".to_string(),
            |folder| folder.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        );

        let body: Element<'_, Message> = if self.games.is_empty() {
            let hint = if self.folder.is_some() {
                "No .pgn files in this folder"
            } else {
                "Open a game or folder to list its games"
            };
            text(hint).size(13).style(style::muted).into()
        } else {
            let items = self.games.iter().map(|path| {
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                let selected = self.game_path.as_ref() == Some(path);
                button(text(name.into_owned()).size(13).height(Fill).align_y(Center))
                    .width(Fill)
                    .height(LIST_ROW_HEIGHT)
                    .padding([0, 10])
                    .style(move |theme, status| style::list_item(theme, status, selected))
                    .on_press(Message::SelectGame(path.clone()))
                    .into()
            });
            // `spacing` puts the scrollbar beside the rows instead of over them.
            scrollable(column(items).spacing(LIST_ROW_GAP))
                .id(GAME_LIST_ID)
                .spacing(6)
                .into()
        };

        // Tall enough for LIST_ROWS games; longer folders scroll.
        let list_height = LIST_ROWS * LIST_ROW_HEIGHT + (LIST_ROWS - 1.0) * LIST_ROW_GAP;
        container(
            column![
                text(heading).size(13).style(style::muted),
                container(body).height(list_height),
            ]
            .spacing(8),
        )
        .padding(10)
        .width(Fill)
        .style(style::panel)
        .into()
    }

    fn sidebar(&self, heatmap: &Heatmap) -> Element<'_, Message> {
        let action = |label: &'static str, message: Message| {
            button(text(label).size(13).width(Fill).align_x(Center))
                .width(Fill)
                .padding([8, 10])
                .style(style::primary_button)
                .on_press(message)
        };
        let gap = SIDEBAR_SPACING;

        // The sidebar is never narrower than SIDEBAR_MIN_WIDTH, so three
        // buttons always fit on one row.
        let file_actions = row![
            action("Open File", Message::OpenFile),
            action("Open Folder", Message::OpenFolder),
            action("Screenshot", Message::Screenshot),
        ]
        .spacing(gap);

        let (ply, total) = self.game.as_ref().map_or((0, 0), Game::progress);
        let progress = text(format!("Move {} of {}", ply.div_ceil(2), total.div_ceil(2)))
            .width(Fill)
            .align_x(Center);

        // Arrow buttons: square jumps to the start and end on the outside,
        // wide previous / next between them.
        let arrow = |icon: &svg::Handle, message: Message, width: Length| {
            let icon = svg(icon.clone())
                .width(ICON_SIZE)
                .height(ICON_SIZE)
                .style(style::button_icon);
            button(center(icon))
                .width(width)
                .height(MOVE_BUTTON_SIZE)
                .padding(0)
                .style(style::primary_button)
                .on_press(message)
        };
        let moves = row![
            arrow(&ICONS.first, Message::RestartGame, Length::Fixed(MOVE_BUTTON_SIZE)),
            arrow(&ICONS.previous, Message::PreviousMove, Fill),
            arrow(&ICONS.next, Message::NextMove, Fill),
            arrow(&ICONS.last, Message::JumpToEnd, Length::Fixed(MOVE_BUTTON_SIZE)),
        ]
        .spacing(gap);

        // Each heat map choice sits above its score, a fifth of the row each.
        let net_score = match heatmap.score() {
            n if n > 0 => format!("+{n}"),
            n => n.to_string(),
        };
        // Each choice is a bordered block, clickable anywhere, painted to
        // match the squares it shows (None keeps the plain panel).
        let group = |label: &'static str, side: Side, score: String, swatch: style::Swatch| {
            let block = container(
                column![
                    radio(label, side, Some(self.side), Message::SideSelected)
                        .style(style::side_radio(swatch)),
                    text(score).size(SCORE_SIZE).width(Fill).align_x(Center),
                ]
                .spacing(6),
            )
            .padding(12)
            .width(Fill)
            .style(style::side_block(swatch));
            mouse_area(block).on_press(Message::SideSelected(side))
        };
        // Player names sit over their side's block: White left, Black right.
        let name = |name: Option<&String>| name.map_or("Unknown", String::as_str).to_owned();
        let (white, black) = match &self.game {
            Some(game) => (name(game.white.as_ref()), name(game.black.as_ref())),
            None => ("White".to_owned(), "Black".to_owned()),
        };
        let players = row![
            text(white).width(Fill),
            text(black).width(Fill).align_x(Right),
        ]
        .spacing(gap);

        let sides = row![
            group(
                "White",
                Side::White,
                heatmap.white_score().to_string(),
                style::Swatch::White
            ),
            group(
                "Both",
                Side::Both,
                net_score,
                style::Swatch::Both(self.heat_colors())
            ),
            group(
                "Tension",
                Side::Tension,
                heatmap.tension_squares().to_string(),
                style::Swatch::Tension(self.heat_colors())
            ),
            // Blank score line keeps the blocks the same height.
            group("None", Side::Neither, " ".into(), style::Swatch::Plain),
            group(
                "Black",
                Side::Black,
                heatmap.black_score().to_string(),
                style::Swatch::Black
            ),
        ]
        .spacing(gap);

        column![
            self.game_list(),
            text(&self.status).size(13).style(style::muted),
            file_actions,
            space().height(SECTION_GAP),
            progress,
            moves,
            space().height(SECTION_GAP),
            players,
            sides,
            self.color_key(),
        ]
        .spacing(12)
        // Top padding matches the board's, so the game list lines up with it.
        .padding(iced::Padding {
            top: BOARD_PADDING,
            right: SIDEBAR_PADDING,
            bottom: 4.0,
            left: SIDEBAR_PADDING,
        })
        .width(Fill)
        .into()
    }
}

impl App {
    /// Control from +4 (white) to -4 (black), in the current heat colours.
    /// Zero shows the tension colour: both sides attack it equally.
    fn color_key(&self) -> Element<'_, Message> {
        let colors = self.heat_colors();
        let squares = (-4..=4).rev().map(|n: i32| {
            let fill = match n {
                0 => colors.tension[0],
                n if n > 0 => colors.white[n as usize - 1],
                n => colors.black[n.unsigned_abs() as usize - 1],
            };
            let label = if n > 0 { format!("+{n}") } else { n.to_string() };
            container(text(label).size(13).color(style::ink_on(fill)))
                .center(Fill)
                .height(KEY_SQUARE_HEIGHT)
                .style(style::square(fill))
                .into()
        });
        row(squares).spacing(4).into()
    }
}

fn shortcut(key: Key) -> Option<Message> {
    match key.as_ref() {
        Key::Named(Named::ArrowLeft | Named::ArrowDown) => Some(Message::PreviousMove),
        Key::Named(Named::ArrowRight | Named::ArrowUp) => Some(Message::NextMove),
        Key::Named(Named::Home) => Some(Message::RestartGame),
        Key::Named(Named::End) => Some(Message::JumpToEnd),
        Key::Named(Named::Escape) => Some(Message::CloseDialog),
        Key::Character(c) => match c.to_ascii_lowercase().as_str() {
            "k" => Some(Message::PreviousMove),
            "j" => Some(Message::NextMove),
            "r" => Some(Message::RestartGame),
            "n" | "c" => Some(Message::SideSelected(Side::Neither)),
            "w" => Some(Message::SideSelected(Side::White)),
            "b" => Some(Message::SideSelected(Side::Black)),
            "t" => Some(Message::SideSelected(Side::Both)),
            "e" => Some(Message::SideSelected(Side::Tension)),
            "o" => Some(Message::OpenFile),
            "f" => Some(Message::ToggleFullscreen),
            "d" => Some(Message::ToggleDarkMode),
            "v" => Some(Message::ToggleColorblind),
            "s" => Some(Message::Screenshot),
            _ => None,
        },
        _ => None,
    }
}

fn board_view<'a>(
    board: &Board,
    heatmap: &Heatmap,
    side: Side,
    colors: &style::HeatColors,
    size: f32,
) -> Element<'a, Message> {
    let ranks = (0..8).rev().map(|rank| {
        let squares = (0..8).map(|file| {
            let square = Square::from_coords(File::new(file), Rank::new(rank));
            let color = heat_color(heatmap, side, colors, square).unwrap_or(if square.is_light() { LIGHT_SQUARE } else { DARK_SQUARE });

            let piece = board.piece_at(square).map(|piece| {
                svg(PIECES[piece_index(piece.color, piece.role)].clone())
                    .width(Fill)
                    .height(Fill)
            });

            container(piece)
                .width(size)
                .height(size)
                .style(style::square(color))
                .into()
        });
        row(squares).spacing(style::SQUARE_GAP).into()
    });

    container(column(ranks).spacing(style::SQUARE_GAP))
        .padding(style::SQUARE_GAP)
        .style(style::board_frame)
        .id(BOARD_ID)
        .into()
}

const LIGHT_SQUARE: Color = Color::from_rgb8(0xf8, 0xf8, 0xff);
const DARK_SQUARE: Color = Color::from_rgb8(0xbb, 0xbb, 0xbb);
fn heat_color(map: &Heatmap, side: Side, colors: &style::HeatColors, square: Square) -> Option<Color> {
    let shade = |n: i32| (n.unsigned_abs() as usize).min(4) - 1;
    let tension = i32::from(map.tension(square));
    match (side, map.control(square, side)) {
        (Side::Tension, _) if tension > 0 => Some(colors.tension[shade(tension)]),
        (Side::Tension | Side::Neither, _) => None,
        (Side::Both, 0) if tension > 0 => Some(colors.tension[0]),
        (_, 0) => None,
        (_, n) if n > 0 => Some(colors.white[shade(n)]),
        (_, n) => Some(colors.black[shade(n)]),
    }
}

fn piece_index(color: PieceColor, role: Role) -> usize {
    let offset = if color == PieceColor::White { 0 } else { 6 };
    offset + (role as usize - 1)
}

/// Indexed by `piece_index`: white pawn..king, then black pawn..king.
const KEY_SQUARE_HEIGHT: f32 = 32.0;
/// Score under each heat map choice.
const SCORE_SIZE: f32 = 22.0;
/// Height of the move buttons, and width of the square jump buttons.
const MOVE_BUTTON_SIZE: f32 = 34.0;
const ICON_SIZE: f32 = 16.0;

struct Icons {
    first: svg::Handle,
    previous: svg::Handle,
    next: svg::Handle,
    last: svg::Handle,
}

static ICONS: LazyLock<Icons> = LazyLock::new(|| {
    let icon = |bytes: &'static [u8]| svg::Handle::from_memory(bytes);
    Icons {
        first: icon(include_bytes!("icons/first.svg")),
        previous: icon(include_bytes!("icons/previous.svg")),
        next: icon(include_bytes!("icons/next.svg")),
        last: icon(include_bytes!("icons/last.svg")),
    }
});

static PIECES: LazyLock<[svg::Handle; 12]> = LazyLock::new(|| {
    macro_rules! piece {
        ($name:literal) => {
            svg::Handle::from_memory(include_bytes!(concat!("pieces/", $name, ".svg")).as_slice())
        };
    }
    [
        piece!("wP"), piece!("wN"), piece!("wB"), piece!("wR"), piece!("wQ"), piece!("wK"),
        piece!("bP"), piece!("bN"), piece!("bB"), piece!("bR"), piece!("bQ"), piece!("bK"),
    ]
});

fn modal<'a>(dialog: Dialog) -> Element<'a, Message> {
    let (title, body) = match dialog {
        Dialog::About => ("About Chess Visualizer", ABOUT),
        Dialog::Instructions => ("Instructions", INSTRUCTIONS),
        Dialog::Shortcuts => ("Keyboard Shortcuts", SHORTCUTS),
    };

    let version = (dialog == Dialog::About)
        .then(|| text(format!("Version {VERSION}")).size(13).style(style::muted));

    let links = (dialog == Dialog::About).then(|| {
        let link = |label: &'static str, url: &'static str| {
            button(text(label).size(13))
                .padding([6, 10])
                .style(style::link_button)
                .on_press(Message::OpenUrl(url))
        };
        row![link("GitHub", GITHUB_URL), link("tlee753.com", WEBSITE_URL)].spacing(8)
    });

    let card = container(
        column![
            column![text(title).size(20)].push(version).spacing(4).align_x(Center),
            text(body),
        ]
        .push(links)
        .push(
            button("Close")
                .padding([8, 18])
                .style(style::primary_button)
                .on_press(Message::CloseDialog),
        )
        .spacing(16)
        .align_x(Center),
    )
    .padding(24)
    .max_width(520)
    .style(style::card);

    opaque(
        mouse_area(center(opaque(card)).style(style::backdrop))
        .on_press(Message::CloseDialog),
    )
}

const ABOUT: &str = "Chess Visualizer was designed and created by tlee753. It is licensed under the MIT open source license for use, modification, and reproduction. Piece artwork by Colin M.L. Burnett (CC BY-SA 3.0).\n\nThank you for using Chess Visualizer!";

const INSTRUCTIONS: &str = "Choose a PGN game with \"Open File\", or a folder of games with \"Open Folder\", then pick games from the list. Until then the board shows the starting position.\n\nGreen squares are controlled by white: the stronger the green, the stronger the control. Red squares are controlled by black. Yellow squares are under tension: white and black control them equally. The Tension view shows only those squares, darker the more pieces each side has on them. Grey or white squares are not controlled by either side. Colorblind Mode swaps green, red and yellow for cyan, magenta and neon green.\n\nThe scores count every square each side attacks; net is white minus black. Tension counts the squares under tension.\n\nUse J/K or the arrow keys to step through a game, R or Home to jump to the start, End to jump to the end, and W, B, T, E or N to show white, black, both, tension or no heat map.";

const SHORTCUTS: &str = "J / → / ↑: Next move
K / ← / ↓: Previous move
R / Home: Jump to start
End: Jump to end
N: No heat map
W: White heat map
B: Black heat map
T: Combined heat map
E: Tension heat map
O: Open file
F: Toggle full screen
D: Toggle dark mode
V: Toggle colorblind mode
S: Save board screenshot
Esc: Close dialog";
