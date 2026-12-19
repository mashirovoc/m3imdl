//! 配色。立ち絵 (chibi_n.png) のピンク・紫・空色から取る。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32); // 0xRRGGBBAA

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Color,
    pub accent2: Color,
    pub accent_foreground: Color,
    pub background: Color,
    pub surface: Color,
    pub text: Color,
    pub text_muted: Color,
    pub border: Color,
    pub ok: Color,
    pub err: Color,
}

impl Palette {
    pub fn pop(dark: bool) -> Palette {
        if dark {
            Palette {
                accent: Color(0xF06BB8FF),
                accent2: Color(0xB57AEEFF),
                accent_foreground: Color(0x2A0F1EFF),
                background: Color(0x150E1AFF),
                surface: Color(0x1E1526FF),
                text: Color(0xF6ECF8FF),
                text_muted: Color(0xA897B4FF),
                border: Color(0x33263FFF),
                ok: Color(0x6FDDA8FF),
                err: Color(0xFF7A8AFF),
            }
        } else {
            Palette {
                accent: Color(0xE0509EFF),
                accent2: Color(0x9A5FE0FF),
                accent_foreground: Color(0xFFFFFFFF),
                background: Color(0xFFF7FBFF),
                surface: Color(0xFFFFFFFF),
                text: Color(0x2B1A33FF),
                text_muted: Color(0x84738CFF),
                border: Color(0xEBD9EEFF),
                ok: Color(0x1FA56BFF),
                err: Color(0xD9344FFF),
            }
        }
    }
}
