use gpui::{AssetSource, Result, SharedString, Svg, svg};
use std::borrow::Cow;

/// The handful of line icons the window needs, embedded as SVG source.
/// GPUI renders an SVG as an alpha mask, so `text_color` sets its color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Plus,
    Folder,
    Trash,
    Close,
    Alert,
    Minus,
    Check,
    Reveal,
    Settings,
    Reset,
    FontFile,
    Chevron,
    Monitor,
    Sun,
    Moon,
    Globe,
    Stop,
}

impl Icon {
    const ALL: [Icon; 17] = [
        Icon::Plus,
        Icon::Folder,
        Icon::Trash,
        Icon::Close,
        Icon::Alert,
        Icon::Minus,
        Icon::Check,
        Icon::Reveal,
        Icon::Settings,
        Icon::Reset,
        Icon::FontFile,
        Icon::Chevron,
        Icon::Monitor,
        Icon::Sun,
        Icon::Moon,
        Icon::Globe,
        Icon::Stop,
    ];
    fn name(self) -> &'static str {
        match self {
            Icon::Plus => "icons/plus.svg",
            Icon::Folder => "icons/folder.svg",
            Icon::Trash => "icons/trash.svg",
            Icon::Close => "icons/close.svg",
            Icon::Alert => "icons/alert.svg",
            Icon::Minus => "icons/minus.svg",
            Icon::Check => "icons/check.svg",
            Icon::Reveal => "icons/reveal.svg",
            Icon::Settings => "icons/settings.svg",
            Icon::Reset => "icons/reset.svg",
            Icon::FontFile => "icons/font-file.svg",
            Icon::Chevron => "icons/chevron.svg",
            Icon::Monitor => "icons/monitor.svg",
            Icon::Sun => "icons/sun.svg",
            Icon::Moon => "icons/moon.svg",
            Icon::Globe => "icons/globe.svg",
            Icon::Stop => "icons/stop.svg",
        }
    }
    fn body(self) -> &'static str {
        match self {
            Icon::Plus => "<path d='M12 5v14M5 12h14'/>",
            Icon::Folder => {
                "<path d='M3 7.5A2.5 2.5 0 0 1 5.5 5H9l2 2.5h7.5A2.5 2.5 0 0 1 21 10v6.5A2.5 2.5 0 0 1 18.5 19h-13A2.5 2.5 0 0 1 3 16.5z'/>"
            }
            Icon::Trash => {
                "<path d='M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3'/>"
            }
            Icon::Close => "<path d='M6 6l12 12M18 6L6 18'/>",
            Icon::Alert => {
                "<path d='M10.3 4.2 2.6 17.5A2 2 0 0 0 4.3 20.5h15.4a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0zM12 9.5v4M12 17h.01'/>"
            }
            Icon::Minus => "<path d='M5 12h14'/>",
            Icon::Check => "<path d='M5 12.5l4.5 4.5L19 7.5'/>",
            Icon::Reveal => {
                "<path d='M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4'/>"
            }
            Icon::Settings => {
                "<path d='m9.4 3 .6-1h4l.6 2.2 1.6.9 2.2-.6 2 3.5-1.6 1.6v2l1.6 1.6-2 3.5-2.2-.6-1.6.9L14 21h-4l-.6-2.2-1.6-.9-2.2.6-2-3.5 1.6-1.6v-2L3.6 9.8l2-3.5 2.2.6 1.6-.9z'/><circle cx='12' cy='11.8' r='3.2'/>"
            }
            Icon::Reset => "<path d='M4 10a8 8 0 1 1 .8 6.1M4 4v6h6'/>",
            Icon::FontFile => {
                "<path stroke-width='1.4' d='M5 2h9l5 5v15H5zM14 2v6h5M8 11h8M12 11v8M10 19h4'/>"
            }
            Icon::Chevron => "<path d='m6 9 6 6 6-6'/>",
            Icon::Monitor => {
                "<rect x='3' y='4' width='18' height='13' rx='2'/><path d='M12 17v3m-4 0h8'/>"
            }
            Icon::Sun => {
                "<circle cx='12' cy='12' r='4'/><path d='M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5'/>"
            }
            Icon::Moon => "<path d='M20 14.4A8.6 8.6 0 0 1 9.6 4a8.5 8.5 0 1 0 10.4 10.4z'/>",
            Icon::Globe => {
                "<circle cx='12' cy='12' r='9'/><ellipse cx='12' cy='12' rx='4' ry='9'/><path d='M3 12h18'/>"
            }
            Icon::Stop => "<rect x='6' y='6' width='12' height='12' rx='2' fill='black'/>",
        }
    }
    pub fn svg(self) -> Svg {
        svg().path(self.name())
    }
}

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::ALL
            .iter()
            .find(|icon| icon.name() == path)
            .map(|icon| {
                Cow::Owned(
                    format!(
                        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' \
                     stroke='black' stroke-width='2' stroke-linecap='round' \
                     stroke-linejoin='round'>{}</svg>",
                        icon.body()
                    )
                    .into_bytes(),
                )
            }))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .iter()
            .map(|icon| icon.name())
            .filter(|name| name.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}
