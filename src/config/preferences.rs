use gpui::{Rgba, rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    #[default]
    Violet,
    Teal,
    Rose,
    Sky,
}

impl Accent {
    pub const ALL: [Accent; 4] = [Self::Violet, Self::Teal, Self::Rose, Self::Sky];

    pub fn label(self) -> &'static str {
        match self {
            Self::Violet => "Violet",
            Self::Teal => "Teal",
            Self::Rose => "Rose",
            Self::Sky => "Sky",
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            Self::Violet => rgb(0xcdbdff),
            Self::Teal => rgb(0x8fd8c7),
            Self::Rose => rgb(0xf0b4ca),
            Self::Sky => rgb(0x9fc3ff),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Preferences {
    accent: Accent,
}

impl Preferences {
    pub fn accent(&self) -> Accent {
        self.accent
    }

    pub fn set_accent(&mut self, accent: Accent) {
        self.accent = accent;
    }
}
