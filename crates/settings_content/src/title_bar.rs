use gpui::WindowButtonLayout;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use settings_macros::{MergeFrom, with_fallible_options};

/// The layout of window control buttons as represented by user settings.
///
/// Custom layout strings use the GNOME `button-layout` format (e.g.
/// `"close:minimize,maximize"`).
#[derive(
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
    JsonSchema,
    MergeFrom,
    Default,
    strum::EnumDiscriminants,
)]
#[strum_discriminants(derive(strum::VariantArray, strum::VariantNames, strum::FromRepr))]
#[schemars(schema_with = "window_button_layout_schema")]
#[serde(from = "String", into = "String")]
pub enum WindowButtonLayoutContent {
    /// Follow the system/desktop configuration.
    #[default]
    PlatformDefault,
    /// Use Zed's built-in standard layout, regardless of system config.
    Standard,
    /// A raw GNOME-style layout string.
    Custom(String),
}

impl WindowButtonLayoutContent {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    pub fn into_layout(self) -> Option<WindowButtonLayout> {
        use util::ResultExt;

        match self {
            Self::PlatformDefault => None,
            Self::Standard => Some(WindowButtonLayout::linux_default()),
            Self::Custom(layout) => WindowButtonLayout::parse(&layout).log_err(),
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    pub fn into_layout(self) -> Option<WindowButtonLayout> {
        None
    }
}

fn window_button_layout_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [
            { "enum": ["platform_default", "standard"] },
            { "type": "string" }
        ]
    })
}

impl From<WindowButtonLayoutContent> for String {
    fn from(value: WindowButtonLayoutContent) -> Self {
        match value {
            WindowButtonLayoutContent::PlatformDefault => "platform_default".to_string(),
            WindowButtonLayoutContent::Standard => "standard".to_string(),
            WindowButtonLayoutContent::Custom(s) => s,
        }
    }
}

impl From<String> for WindowButtonLayoutContent {
    fn from(layout_string: String) -> Self {
        match layout_string.as_str() {
            "platform_default" => Self::PlatformDefault,
            "standard" => Self::Standard,
            _ => Self::Custom(layout_string),
        }
    }
}

/// Controls when the title bar is visible.
///
/// Only has an effect on Linux and FreeBSD.
#[derive(
    Copy,
    Clone,
    PartialEq,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
    MergeFrom,
    Debug,
    strum::VariantArray,
    strum::VariantNames,
)]
#[serde(rename_all = "snake_case")]
pub enum TitleBarVisibility {
    /// Always show the title bar.
    #[default]
    Always,
    /// Never show the title bar.
    Never,
    /// Hide the title bar only while the window is fullscreen.
    HideInFullScreen,
}

impl TitleBarVisibility {
    /// Resolves whether the title bar should currently be shown.
    ///
    /// On platforms other than Linux and FreeBSD this always returns `true`, so
    /// the setting is a no-op there (the same pattern the Linux-only
    /// `button_layout` follows).
    pub fn should_show(&self, is_fullscreen: bool) -> bool {
        let platform_supports_hiding = cfg!(any(target_os = "linux", target_os = "freebsd"));
        if !platform_supports_hiding {
            return true;
        }
        match self {
            TitleBarVisibility::Always => true,
            TitleBarVisibility::Never => false,
            TitleBarVisibility::HideInFullScreen => !is_fullscreen,
        }
    }
}

#[with_fallible_options]
#[derive(Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema, MergeFrom, Debug)]
pub struct TitleBarSettingsContent {
    /// Whether to show git status indicators on the branch icon in the title bar.
    /// When enabled, the branch icon changes to reflect the current repository
    /// status (e.g. modified, added, deleted, or conflict).
    ///
    /// Default: false
    pub show_branch_status_icon: Option<bool>,
    /// Whether to show onboarding banners in the title bar.
    ///
    /// Default: true
    pub show_onboarding_banner: Option<bool>,
    /// Whether to show user avatar in the title bar.
    ///
    /// Default: true
    pub show_user_picture: Option<bool>,
    /// Whether to show the branch name button in the titlebar.
    ///
    /// Default: true
    pub show_branch_name: Option<bool>,
    /// Whether to show the project host and name in the titlebar.
    ///
    /// Default: true
    pub show_project_items: Option<bool>,
    /// Whether to show the sign in button in the title bar.
    ///
    /// Default: true
    pub show_sign_in: Option<bool>,
    /// Whether to show the user menu button in the title bar.
    ///
    /// Default: true
    pub show_user_menu: Option<bool>,
    /// Whether to show the menus in the title bar.
    ///
    /// Default: false
    pub show_menus: Option<bool>,
    /// When to show the title bar (Linux and FreeBSD only).
    ///
    /// - "always": always show the title bar.
    /// - "never": always hide the title bar, reclaiming its vertical space for
    ///   the editor. Useful in tiling window managers.
    /// - "hide_in_full_screen": hide the title bar only while the window is
    ///   fullscreen.
    ///
    /// On other platforms this setting has no effect.
    ///
    /// Note: with client-side decorations (the default on Linux), hiding the
    /// title bar also removes the window controls (minimize, maximize, close).
    ///
    /// Default: "always"
    pub show: Option<TitleBarVisibility>,
    /// The layout of window control buttons in the title bar (Linux only).
    ///
    /// This can be set to "platform_default" to follow the system configuration, or
    /// "standard" to use Zed's built-in layout. For custom layouts, use a
    /// GNOME-style layout string like "close:minimize,maximize".
    ///
    /// Default: "platform_default"
    pub button_layout: Option<WindowButtonLayoutContent>,
}

#[cfg(test)]
mod tests {
    use super::TitleBarVisibility;

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn should_show_resolves_each_variant() {
        assert!(TitleBarVisibility::Always.should_show(false));
        assert!(TitleBarVisibility::Always.should_show(true));
        assert!(!TitleBarVisibility::Never.should_show(false));
        assert!(!TitleBarVisibility::Never.should_show(true));
        assert!(TitleBarVisibility::HideInFullScreen.should_show(false));
        assert!(!TitleBarVisibility::HideInFullScreen.should_show(true));
    }

    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    #[test]
    fn setting_is_a_noop_off_linux() {
        for visibility in [
            TitleBarVisibility::Always,
            TitleBarVisibility::Never,
            TitleBarVisibility::HideInFullScreen,
        ] {
            assert!(visibility.should_show(false));
            assert!(visibility.should_show(true));
        }
    }
}
