use gpui::{Hsla, rgb, rgba};

pub const SANS: &str = "Adwaita Sans";
pub const MONO: &str = "Noto Sans Mono";

pub fn background() -> Hsla {
    rgb(0x000000).into()
}

pub fn sidebar() -> Hsla {
    rgb(0x0a0a0a).into()
}

pub fn card() -> Hsla {
    rgb(0x0d0d0d).into()
}

pub fn card_raised() -> Hsla {
    rgb(0x141414).into()
}

pub fn popover() -> Hsla {
    rgb(0x101010).into()
}

pub fn foreground() -> Hsla {
    rgb(0xf5f5f5).into()
}

pub fn foreground_soft() -> Hsla {
    rgb(0xd4d4d4).into()
}

pub fn muted() -> Hsla {
    rgb(0xa3a3a3).into()
}

pub fn subtle() -> Hsla {
    rgb(0x737373).into()
}

pub fn faint() -> Hsla {
    rgb(0x525252).into()
}

pub fn border() -> Hsla {
    rgba(0xffffff14).into()
}

pub fn border_soft() -> Hsla {
    rgba(0xffffff0d).into()
}

pub fn hover() -> Hsla {
    rgba(0xffffff0a).into()
}

pub fn selected() -> Hsla {
    rgba(0xffffff12).into()
}

pub fn raised() -> Hsla {
    rgba(0xffffff08).into()
}

pub fn input() -> Hsla {
    rgba(0xffffff12).into()
}

pub fn primary() -> Hsla {
    rgb(0x3b82f6).into()
}

pub fn primary_soft() -> Hsla {
    rgba(0x3b82f62e).into()
}

pub fn focus_border() -> Hsla {
    rgba(0x3b82f680).into()
}

pub fn amber() -> Hsla {
    rgb(0xfbbf24).into()
}

pub fn amber_soft() -> Hsla {
    rgba(0xfbbf2424).into()
}

pub fn green() -> Hsla {
    rgb(0x34d399).into()
}

pub fn green_soft() -> Hsla {
    rgba(0x34d39924).into()
}

pub fn red() -> Hsla {
    rgb(0xf87171).into()
}

pub fn red_soft() -> Hsla {
    rgba(0xf8717124).into()
}

pub fn purple() -> Hsla {
    rgb(0xc084fc).into()
}

pub fn selection() -> Hsla {
    rgba(0x3b82f64d).into()
}

pub fn code_background() -> Hsla {
    rgba(0xffffff0f).into()
}

pub fn message_background() -> Hsla {
    rgb(0x161616).into()
}
