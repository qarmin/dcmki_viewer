//! The look of the Slint viewer on zelazo primitives: its theme, tokens, icons and the pieces every panel is made of.

mod icons;
pub mod tokens;
mod widgets;
mod windowed;

pub use icons::{Icon, assets, icon, turned};
pub use widgets::{
    IconButton, badge, boxed, column, divider_line, filled, fixed, grow, handle, line, row, text_button,
};
pub use windowed::windowed;
use zelazo::theme::Theme;

pub fn theme() -> Theme {
    zelazo::theme::load(include_str!("dcmki.toml")).map_or_else(|_| Theme::dark(), |loaded| loaded.theme)
}
