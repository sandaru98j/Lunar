use std::sync::OnceLock;

const TAG_MASK: u32 = 0xFF00_0000;
const TAG_THEME: u32 = 0x0100_0000;

#[derive(Clone, Copy, Debug)]
pub struct Col(pub u32);

struct Palette {
    colors: [u32; 45],
}

const NORD: Palette = Palette {
    colors: [
        0x1e222a, // 0  CRUST
        0x242933, // 1  MANTLE (@bg_dark)
        0x2e3440, // 2  BASE (@bg)
        0x3b4252, // 3  SURFACE0 (@surface)
        0x434c5e, // 4  SURFACE1 (@surface2)
        0x4c566a, // 5  SURFACE2 (@muted)
        0x88c0d0, // 6  MAUVE / ACC (@accent)
        0x8fbcbb, // 7  LAVENDER / LINE
        0xb48ead, // 8  PINK / VIOLET
        0x81a1c1, // 9  BLUE (@blue)
        0x88c0d0, // 10 SKY
        0x8fbcbb, // 11 TEAL
        0xa3be8c, // 12 GREEN_ (@green)
        0xebcb8b, // 13 YELLOW_ (@yellow)
        0xd08770, // 14 PEACH
        0xbf616a, // 15 RED_ (@red)
        0x242933, // 16 MENU (@bg_dark)
        0xeceff4, // 17 T1 (@fg_bright)
        0xd8dee9, // 18 T2 (@fg)
        0x9aa5b8, // 19 T3 (@fg_dim)
        0xd8dee9, // 20 TERM_FG
        0x616e88, // 21 SX_COM
        0xd8dee9, // 22 SX_TXT
        0x81a1c1, // 23 IC_BLUE
        0xa3be8c, // 24 IC_GREEN
        0xd08770, // 25 IC_PEACH
        0xbf616a, // 26 IC_RED
        0xb48ead, // 27 IC_MAUVE
        0x88c0d0, // 28 IC_SKY
        0xebcb8b, // 29 IC_YELLOW
        0xb48ead, // 30 IC_PINK
        0x8fbcbb, // 31 IC_TEAL
        0x9aa5b8, // 32 IC_GRAY
        0xbf616a, // 33 IC_ROSE
        0xd08770, // 34 IC_TAN
        0x88c0d0, // 35 FOLDER_TOP (Nord Frost accent folders)
        0x81a1c1, // 36 FOLDER_BOT
        0x5e81ac, // 37 FOLDER_BACK
        0x2e3440, // 38 FOLDER_EMB
        0xeceff4, // 39 PAPER
        // Terminal palette extras matching foot.ini [colors-dark]
        0x3b4252, // 40 TERM_0
        0xe5e9f0, // 41 TERM_7
        0x4c566a, // 42 TERM_8
        0x8fbcbb, // 43 TERM_14
        0xeceff4, // 44 TERM_15
    ],
};

const DRACULA: Palette = Palette {
    colors: [
        0x191a21, // 0  CRUST
        0x21222c, // 1  MANTLE (@bg_dark)
        0x282a36, // 2  BASE (@bg)
        0x44475a, // 3  SURFACE0 (@surface)
        0x383a59, // 4  SURFACE1 (@surface2)
        0x6272a4, // 5  SURFACE2 (@muted)
        0xbd93f9, // 6  MAUVE / ACC (@accent)
        0xd6acff, // 7  LAVENDER / LINE
        0xff79c6, // 8  PINK / VIOLET
        0x8be9fd, // 9  BLUE (@blue)
        0xa4ffff, // 10 SKY
        0x8be9fd, // 11 TEAL
        0x50fa7b, // 12 GREEN_ (@green)
        0xf1fa8c, // 13 YELLOW_ (@yellow)
        0xffb86c, // 14 PEACH
        0xff5555, // 15 RED_ (@red)
        0x21222c, // 16 MENU (@bg_dark)
        0xffffff, // 17 T1 (@fg_bright)
        0xf8f8f2, // 18 T2 (@fg)
        0xa5b0d6, // 19 T3 (@fg_dim)
        0xf8f8f2, // 20 TERM_FG
        0x6272a4, // 21 SX_COM
        0xf8f8f2, // 22 SX_TXT
        0x8be9fd, // 23 IC_BLUE
        0x50fa7b, // 24 IC_GREEN
        0xffb86c, // 25 IC_PEACH
        0xff5555, // 26 IC_RED
        0xbd93f9, // 27 IC_MAUVE
        0x8be9fd, // 28 IC_SKY
        0xf1fa8c, // 29 IC_YELLOW
        0xff79c6, // 30 IC_PINK
        0x8be9fd, // 31 IC_TEAL
        0xa5b0d6, // 32 IC_GRAY
        0xff79c6, // 33 IC_ROSE
        0xffb86c, // 34 IC_TAN
        0xbd93f9, // 35 FOLDER_TOP (Dracula purple accent folders)
        0x9580ff, // 36 FOLDER_BOT
        0x6272a4, // 37 FOLDER_BACK
        0x282a36, // 38 FOLDER_EMB
        0xf8f8f2, // 39 PAPER
        // Terminal palette extras matching foot.ini [colors-light]
        0x21222c, // 40 TERM_0
        0xf8f8f2, // 41 TERM_7
        0x6272a4, // 42 TERM_8
        0xa4ffff, // 43 TERM_14
        0xffffff, // 44 TERM_15
    ],
};

fn active() -> &'static Palette {
    static PAL: OnceLock<&'static Palette> = OnceLock::new();
    PAL.get_or_init(|| {
        let state = gtk::glib::user_config_dir().join("theme-switch").join("current");
        let name = std::fs::read_to_string(state).unwrap_or_default();
        if name.trim().eq_ignore_ascii_case("dracula") {
            &DRACULA
        } else {
            &NORD
        }
    })
}

const fn slot(i: u32) -> Col {
    Col(TAG_THEME | i)
}

impl PartialEq for Col {
    fn eq(&self, other: &Self) -> bool {
        self.resolve() == other.resolve()
    }
}
impl Eq for Col {}

impl Col {
    #[inline]
    pub fn resolve(self) -> u32 {
        if self.0 & TAG_MASK == TAG_THEME {
            active().colors[(self.0 & 0x00FF_FFFF) as usize]
        } else {
            self.0 & 0x00FF_FFFF
        }
    }
    pub fn rgb(self) -> (f64, f64, f64) {
        let v = self.resolve();
        (((v >> 16) & 255) as f64 / 255.0, ((v >> 8) & 255) as f64 / 255.0, (v & 255) as f64 / 255.0)
    }
    pub fn hex(self) -> String {
        format!("#{:06x}", self.resolve())
    }
    pub fn mix(self, o: Col, t: f64) -> Col {
        let (a, b) = (self.rgb(), o.rgb());
        let f = |x: f64, y: f64| ((x + (y - x) * t) * 255.0).round().clamp(0.0, 255.0) as u32;
        Col((f(a.0, b.0) << 16) | (f(a.1, b.1) << 8) | f(a.2, b.2))
    }
    pub fn luma(self) -> f64 {
        let (r, g, b) = self.rgb();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    pub fn rgba(self, a: f64) -> gtk::gdk::RGBA {
        let (r, g, b) = self.rgb();
        gtk::gdk::RGBA::new(r, g, b, a)
    }
}

pub const CRUST: Col = slot(0);
pub const MANTLE: Col = slot(1);
pub const BASE: Col = slot(2);
pub const SURFACE0: Col = slot(3);
pub const SURFACE1: Col = slot(4);
pub const SURFACE2: Col = slot(5);
pub const MAUVE: Col = slot(6);
pub const LAVENDER: Col = slot(7);
pub const PINK: Col = slot(8);
pub const BLUE: Col = slot(9);
pub const SKY: Col = slot(10);
pub const TEAL: Col = slot(11);
pub const GREEN_: Col = slot(12);
pub const YELLOW_: Col = slot(13);
pub const PEACH: Col = slot(14);
pub const RED_: Col = slot(15);

pub const MENU: Col = slot(16);

pub const GLASS: Col = BASE;
pub const WASH: Col = MAUVE;
pub const LINE: Col = LAVENDER;
pub const ACC: Col = MAUVE;
pub const T1: Col = slot(17);
pub const T2: Col = slot(18);
pub const T3: Col = slot(19);
pub const AMBER: Col = YELLOW_;
pub const RED: Col = RED_;
pub const GREEN: Col = GREEN_;
pub const VIOLET: Col = PINK;
pub const WHITE: Col = Col(0xffffff);

pub const UI: &str = "JetBrains Mono";
pub const MONO: &str = "JetBrains Mono";
pub const NERD: &str = "JetBrains Mono, Symbols Nerd Font Mono";

pub const TERM_PALETTE: [Col; 16] = [
    slot(40), RED_, GREEN_, YELLOW_, BLUE, PINK, SKY, slot(41),
    slot(42), RED_, GREEN_, YELLOW_, BLUE, PINK, slot(43), slot(44),
];
pub const TERM_FG: Col = slot(20);

pub const IC_BLUE: Col = slot(23);
pub const IC_GREEN: Col = slot(24);
pub const IC_PEACH: Col = slot(25);
pub const IC_RED: Col = slot(26);
pub const IC_MAUVE: Col = slot(27);
pub const IC_SKY: Col = slot(28);
pub const IC_YELLOW: Col = slot(29);
pub const IC_PINK: Col = slot(30);
pub const IC_TEAL: Col = slot(31);
pub const IC_GRAY: Col = slot(32);
pub const IC_ROSE: Col = slot(33);
pub const IC_TAN: Col = slot(34);
pub const FOLDER_TOP: Col = slot(35);
pub const FOLDER_BOT: Col = slot(36);
pub const FOLDER_BACK: Col = slot(37);
pub const FOLDER_EMB: Col = slot(38);
pub const PAPER: Col = slot(39);

pub const SHEET_EXT: &[&str] = &["xls", "xlsx", "ods", "csv", "tsv", "numbers"];
pub const SLIDES_EXT: &[&str] = &["ppt", "pptx", "odp", "key"];

pub fn place_col(label: &str) -> Col {
    match label {
        "Home" | "Documents" => IC_BLUE,
        "Recent" => IC_MAUVE,
        "Desktop" | "This PC" => IC_SKY,
        "Downloads" => IC_GREEN,
        "Music" => IC_ROSE,
        "Pictures" => IC_PINK,
        "Videos" => IC_PEACH,
        "Trash" => IC_GRAY,
        "Network" => IC_TEAL,
        _ => T2,
    }
}

pub const SX_KW: Col = MAUVE;
pub const SX_STR: Col = GREEN_;
pub const SX_NUM: Col = PEACH;
pub const SX_COM: Col = slot(21);
pub const SX_CALL: Col = BLUE;
pub const SX_TYPE: Col = YELLOW_;
pub const SX_OP: Col = SKY;
pub const SX_TXT: Col = slot(22);

const CSS_TPL: &str = r#"
window.lunar, window.lunar > * { background: transparent; border-radius: 0; }
.lunar-paned > separator { background: {S0}; background-image: none; border: none;
                           box-shadow: none; min-height: 1px; margin: 0; }
.lunar-paned > separator:hover { background-color: {MAUVE}; }
.lunar-split > separator { min-width: 1px; min-height: 0; margin: 0 -8px 0 0; padding: 0 8px 0 0;
                           background-color: transparent; background-image: image({S0});
                           background-size: 1px 1px; background-repeat: repeat-y; background-position: left; }
.lunar-split > separator:hover { background-color: transparent; background-image: image({MAUVE}); }

entry.lunar-search, entry.lunar-loc {
    background: {MANTLE@0.72}; background-image: none; color: {T1}; border: 1px solid {S0};
    border-radius: 0; box-shadow: none; font-family: '{UI}'; font-size: 12px;
    padding: 0 10px; min-height: 30px; caret-color: {MAUVE}; }
entry.lunar-search:hover { border-color: {S1}; }
entry.lunar-search:focus, entry.lunar-loc:focus {
    border-color: {MAUVE}; background: {MANTLE@0.92}; box-shadow: inset 0 -2px {MAUVE}; }
entry.lunar-search image { color: {T2@0.6}; }
entry.lunar-search selection, entry.lunar-loc selection { background-color: {MAUVE@0.35}; color: {T1}; }

.lunar-pick { background: {S0@0.85}; border: 1px solid {MAUVE}; border-radius: 0; padding: 7px 10px; }
.lunar-pick label { color: {T1}; font-family: '{UI}'; font-size: 12px; }
.lunar-pick label.dim { color: {T2@0.7}; }
.lunar-pick button { background: {S0}; background-image: none; color: {T1}; border: 1px solid {S1}; border-radius: 0;
                     box-shadow: none; padding: 4px 14px; font-family: '{UI}'; font-size: 12px; }
.lunar-pick button:hover { background: {S1}; border-color: {MAUVE}; }
.lunar-pick button.suggested-action { background: {MAUVE}; color: {BASE}; border-color: {MAUVE}; font-weight: 600; }
.lunar-pick button.suggested-action:hover { background: {LAV}; }

menu, .context-menu { background-color: {MENU@0.96}; border: 1px solid {S1}; border-radius: 0;
                      padding: 4px 0; box-shadow: none; }
menu menuitem { color: {T2}; padding: 5px 12px; border-radius: 0; margin: 0;
                font-family: '{UI}'; font-size: 12px; }
menu menuitem:hover { background-color: {S0}; color: {MAUVE}; }
menu menuitem:disabled label { color: {T3@0.5}; }
menu menuitem .accel { color: {T3}; font-family: '{MONO}'; font-size: 10px; }
menu separator { background-color: {S0}; margin: 4px 0; min-height: 1px; }
menu arrow { color: {T2}; }

.lunar-dialog { background-color: {BASE}; color: {T2}; border-radius: 0; }
.lunar-dialog headerbar, .lunar-dialog .titlebar { background: {MANTLE}; background-image: none;
                                                    border-bottom: 1px solid {S0}; box-shadow: none; color: {T1}; }
.lunar-dialog headerbar .title { color: {T1}; font-weight: 600; }
.lunar-dialog label { color: {T2}; font-family: '{UI}'; }
.lunar-dialog label.dim { color: {T3}; }
.lunar-dialog label.heading { color: {T3}; font-family: '{MONO}'; font-size: 10px;
                              letter-spacing: 1.5px; }
.lunar-dialog label.err { color: {RED}; }
.lunar-dialog button label { color: inherit; }
.lunar-dialog label.big { font-size: 14px; font-weight: 600; color: {T1}; }
.lunar-dialog entry, .lunar-dialog spinbutton {
    background: {MANTLE}; background-image: none; color: {T1}; border: 1px solid {S0};
    border-radius: 0; box-shadow: none; padding: 6px 10px; caret-color: {MAUVE}; }
.lunar-dialog entry:focus, .lunar-dialog spinbutton:focus { border-color: {MAUVE}; }
.lunar-dialog entry selection, .lunar-dialog spinbutton selection {
    background-color: {MAUVE@0.40}; color: {T1}; }
.lunar-dialog button { background: {S0}; background-image: none; color: {T2}; border: 1px solid {S1};
                       border-radius: 0; box-shadow: none; padding: 6px 14px; text-shadow: none; }
.lunar-dialog button:hover { background: {S1}; color: {T1}; border-color: {MAUVE}; }
.lunar-dialog button:disabled { color: {T3@0.5}; background: {MANTLE}; }
.lunar-dialog button.suggested-action { background: {MAUVE}; color: {BASE}; border-color: {MAUVE}; font-weight: 600; }
.lunar-dialog button.suggested-action:hover { background: {LAV}; }
.lunar-dialog button.suggested-action:disabled { background: {MAUVE@0.35}; color: {BASE@0.6}; }
.lunar-dialog button.destructive-action { background: {RED}; color: {BASE}; border-color: {RED}; }
.lunar-dialog button.titlebutton { background: transparent; border: none; padding: 4px; border-radius: 0; }
.lunar-dialog check, .lunar-dialog radio { background: {S0}; background-image: none;
                                           border: 1px solid {S2}; border-radius: 0; color: {BASE}; box-shadow: none; }
.lunar-dialog check:checked, .lunar-dialog radio:checked { background: {MAUVE}; background-image: none;
                                                           border-color: {MAUVE}; color: {BASE}; }
.lunar-dialog combobox button, .lunar-dialog combobox { color: {T2}; }
.lunar-dialog scrolledwindow { border: 1px solid {S0}; border-radius: 0; }
.lunar-dialog treeview.view { background: {MANTLE}; color: {T2}; font-family: '{UI}'; }
.lunar-dialog treeview.view:selected { background: {S0}; color: {MAUVE}; }
.lunar-dialog treeview.view header button { background: {BASE}; border-radius: 0; color: {T3}; }
.lunar-dialog separator { background: {S0}; min-height: 1px; }
.lunar-dialog progressbar trough { background: {S0}; min-height: 4px; border-radius: 0; }
.lunar-dialog progressbar progress { background: {MAUVE}; min-height: 4px; border-radius: 0; }
.lunar-dialog notebook > header { background: {MANTLE}; }
.lunar-dialog frame > border { border-color: {S0}; }
"#;

pub fn css() -> String {
    let lookup = |name: &str| -> Option<String> {
        Some(match name {
            "CRUST" => CRUST.hex(),
            "MANTLE" => MANTLE.hex(),
            "BASE" => BASE.hex(),
            "S0" => SURFACE0.hex(),
            "S1" => SURFACE1.hex(),
            "S2" => SURFACE2.hex(),
            "MAUVE" => MAUVE.hex(),
            "LAV" => LAVENDER.hex(),
            "RED" => RED_.hex(),
            "T1" => T1.hex(),
            "T2" => T2.hex(),
            "T3" => T3.hex(),
            "MENU" => MENU.hex(),
            "UI" => UI.to_string(),
            "MONO" => MONO.to_string(),
            _ => return None,
        })
    };
    let col = |name: &str| -> Option<Col> {
        Some(match name {
            "CRUST" => CRUST,
            "MANTLE" => MANTLE,
            "BASE" => BASE,
            "S0" => SURFACE0,
            "S1" => SURFACE1,
            "S2" => SURFACE2,
            "MAUVE" => MAUVE,
            "LAV" => LAVENDER,
            "RED" => RED_,
            "T1" => T1,
            "T2" => T2,
            "T3" => T3,
            "MENU" => MENU,
            _ => return None,
        })
    };
    let mut out = String::with_capacity(CSS_TPL.len() + 2048);
    let mut rest = CSS_TPL;
    while let Some(i) = rest.find('{') {
        let tail = &rest[i + 1..];
        let end = tail.find('}');
        let slot = end.map(|e| &tail[..e]).filter(|s| {
            !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '@' || c == '.')
        });
        match slot {
            Some(s) => {
                out.push_str(&rest[..i]);
                let (name, alpha) = match s.split_once('@') {
                    Some((n, a)) => (n, Some(a)),
                    None => (s, None),
                };
                match (alpha, col(name)) {
                    (Some(a), Some(c)) => {
                        let (r, g, b) = c.rgb();
                        out.push_str(&format!(
                            "rgba({},{},{},{})",
                            (r * 255.0).round(),
                            (g * 255.0).round(),
                            (b * 255.0).round(),
                            a
                        ));
                    }
                    _ => out.push_str(&lookup(name).unwrap_or_default()),
                }
                rest = &tail[s.len() + 1..];
            }
            None => {
                out.push_str(&rest[..=i]);
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}
