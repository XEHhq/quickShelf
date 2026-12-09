//! Built-in UI components.
//!
//! Provides containers, divs, buttons, inputs, lists, panels and image
//! containers. All are config-driven and can be extended by applications via
//! the `Component` trait without modifying QuickShelf core.

pub mod button;
pub mod container;
pub mod div;
pub mod image;
pub mod input;
pub mod list;
pub mod panel;

pub use button::Button;
pub use container::Container;
pub use div::Div;
pub use image::Image;
pub use input::Input;
pub use list::List;
pub use panel::Panel;
