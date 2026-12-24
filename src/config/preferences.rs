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
            Self::Violet => rgb(0xb7a5f7),
            Self::Teal => rgb(0x74d8c4),
            Self::Rose => rgb(0xf2a7c3),
            Self::Sky => rgb(0x86bdf7),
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
