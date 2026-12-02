//! Fluent 2 component names backed by Ely's GPUI components.

use gpui::{rgb, rgba, App};

use crate::theme::{ActiveTheme, Mode, Palette, Theme};

pub use crate::buttons::{Button, ButtonVariant};
pub use crate::data_display::{Avatar, AvatarGroup, Badge, Carousel, Tag, UserChip as Persona};
pub use crate::feedback::{Banner as MessageBar, Toast};
pub use crate::forms::{
    CheckState, Checkbox, Choice, Combobox, FormField as Field, FormLabel as InfoLabel, Input,
    ListBox as Select, NumberInput as SpinButton, RadioGroup, Rating, SearchInput as SearchBox,
    Select as Dropdown, Slider, Switch, TagInput as TagPicker, TextInput as Textarea,
};
pub use crate::layout::{Accordion, AccordionItem, Card, CardHeader, Drawer};
pub use crate::lists::{List, ListItem, Tree};
pub use crate::menus::{DropdownMenu, Menu, MenuItem};
pub use crate::motion::{ProgressBar, Skeleton, Spinner};
pub use crate::navigation::{Breadcrumb, Crumb, NavGroup, NavItem as Nav, Tabs as TabList};
pub use crate::overlays::{Dialog, Popover};
pub use crate::primitives::{Divider, Icon, Image, Tooltip};
pub use crate::primitives::{IconName, Severity};
pub use crate::shell::Toolbar;
pub use crate::theme::{ActiveTheme as FluentTheme, Mode as ThemeMode};
pub use crate::typography::{ExternalLink, Label, Link, Paragraph as Text};

/// Initializes Ely and applies Fluent 2's brand and neutral surface colors.
pub struct FluentProvider;

impl FluentProvider {
    pub fn init(cx: &mut App) -> anyhow::Result<()> {
        crate::init(cx)?;
        let initial_mode = cx.theme().mode();
        for mode in [Mode::Light, Mode::Dark] {
            Theme::set_mode_now(mode, cx);
            let mut palette = cx.theme().palette();
            apply_palette(mode, &mut palette);
            Theme::set_palette(mode, Some(palette), cx);
        }
        Theme::set_mode_now(initial_mode, cx);
        Ok(())
    }

    pub fn set_mode(mode: Mode, cx: &mut App) {
        Theme::set_mode(mode, cx);
    }
}

fn apply_palette(mode: Mode, palette: &mut Palette) {
    match mode {
        Mode::Light => {
            palette.bg = rgb(0xf5f5f5).into();
            palette.surface = rgb(0xffffff).into();
            palette.sunken = rgb(0xf0f0f0).into();
            palette.overlay = rgb(0xffffff).into();
            palette.hover = rgb(0xf5f5f5).into();
            palette.active = rgb(0xebebeb).into();
            palette.border = rgb(0xd1d1d1).into();
            palette.border_strong = rgb(0x8a8886).into();
            palette.fg = rgb(0x242424).into();
            palette.fg_muted = rgb(0x616161).into();
            palette.fg_subtle = rgb(0x707070).into();
            palette.fg_disabled = rgb(0xbdbdbd).into();
            palette.accent = rgb(0x0f6cbd).into();
            palette.accent_hover = rgb(0x115ea3).into();
            palette.on_accent = rgb(0xffffff).into();
            palette.focus = rgb(0x0f6cbd).into();
            palette.link = rgb(0x115ea3).into();
            palette.selection = rgba(0x0f6cbd33).into();
        }
        Mode::Dark => {
            palette.bg = rgb(0x292929).into();
            palette.surface = rgb(0x1f1f1f).into();
            palette.sunken = rgb(0x141414).into();
            palette.overlay = rgb(0x292929).into();
            palette.hover = rgb(0x383838).into();
            palette.active = rgb(0x424242).into();
            palette.border = rgb(0x424242).into();
            palette.border_strong = rgb(0x707070).into();
            palette.fg = rgb(0xffffff).into();
            palette.fg_muted = rgb(0xd6d6d6).into();
            palette.fg_subtle = rgb(0xadadad).into();
            palette.fg_disabled = rgb(0x777777).into();
            palette.accent = rgb(0x479ef5).into();
            palette.accent_hover = rgb(0x62abf5).into();
            palette.on_accent = rgb(0x1f1f1f).into();
            palette.focus = rgb(0x479ef5).into();
            palette.link = rgb(0x479ef5).into();
            palette.selection = rgba(0x479ef533).into();
        }
    }
}
