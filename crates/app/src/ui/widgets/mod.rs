//! Reusable controls. They know neither the engine nor the app state, only
//! their input values (see docs/UI-GUIDELINES.md, section 4).

pub mod color_picker;
pub mod dialog;
pub mod dip_switch;
pub mod drag;
pub mod fader;
pub mod icon_library;
pub mod icons;
pub mod knob;
pub mod limit_pad;
pub mod menu;
pub mod range_slider;
pub mod scene_card;
pub mod section;
pub mod segmented;
pub mod stage_canvas;
pub mod swatch;
pub mod time_field;
pub mod toggle;
pub mod wheel;
pub mod xy_pad;

pub use dialog::{form, text_field, Dialog};
pub use dip_switch::DipSwitch;
pub use fader::{Fader, FaderEvent};
pub use icons::{Icon, IconButton};
pub use limit_pad::LimitPad;
pub use range_slider::RangeSlider;
pub use scene_card::SceneCard;
pub use section::{fold_section, section_header};
pub use segmented::Segmented;
pub use stage_canvas::{CanvasMode, StageCanvas, StageInteraction};
pub use swatch::Swatch;
pub use toggle::Toggle;
pub use xy_pad::XyPad;
