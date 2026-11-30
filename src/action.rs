use inquire::ui::{Attributes, Color, RenderConfig, StyleSheet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Create,
    CreateWithDir,
    Attach,
    Delete,
    Prune,
    Exit,
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::Create => write!(f, "Create new session"),
            Action::CreateWithDir => write!(f, "Create new session with directory"),
            Action::Attach => write!(f, "Attach to session"),
            Action::Delete => write!(f, "Delete session"),
            Action::Prune => write!(f, "Prune sessions"),
            Action::Exit => write!(f, "Exit"),
        }
    }
}

impl Action {
    fn color(&self) -> Color {
        match self {
            Action::Create | Action::CreateWithDir => Color::LightGreen,
            Action::Attach => Color::LightCyan,
            Action::Delete | Action::Prune => Color::LightRed,
            Action::Exit => Color::White,
        }
    }

    fn highlight_color(&self) -> Color {
        match self {
            Action::Create | Action::CreateWithDir => Color::DarkGreen,
            Action::Attach => Color::DarkCyan,
            Action::Delete | Action::Prune => Color::DarkRed,
            Action::Exit => Color::DarkGrey,
        }
    }

    pub fn render_config(&self) -> RenderConfig<'static> {
        RenderConfig {
            prompt: StyleSheet::new()
                .with_attr(Attributes::BOLD)
                .with_fg(self.color()),
            selected_option: Some(
                StyleSheet::new()
                    .with_fg(Color::Black)
                    .with_bg(self.highlight_color()),
            ),
            ..RenderConfig::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_display_create() {
        assert_eq!(Action::Create.to_string(), "Create new session");
    }

    #[test]
    fn action_display_create_with_dir() {
        assert_eq!(
            Action::CreateWithDir.to_string(),
            "Create new session with directory"
        );
    }

    #[test]
    fn action_display_attach() {
        assert_eq!(Action::Attach.to_string(), "Attach to session");
    }

    #[test]
    fn action_display_delete() {
        assert_eq!(Action::Delete.to_string(), "Delete session");
    }

    #[test]
    fn action_display_exit() {
        assert_eq!(Action::Exit.to_string(), "Exit");
    }

    #[test]
    fn action_color_returns_white_for_exit() {
        assert_eq!(Action::Exit.color(), Color::White);
    }

    #[test]
    fn action_highlight_color_returns_dark_grey_for_exit() {
        assert_eq!(Action::Exit.highlight_color(), Color::DarkGrey);
    }

    #[test]
    fn action_color_returns_light_green_for_create() {
        assert_eq!(Action::Create.color(), Color::LightGreen);
    }

    #[test]
    fn action_color_returns_light_green_for_create_with_dir() {
        assert_eq!(Action::CreateWithDir.color(), Color::LightGreen);
    }

    #[test]
    fn action_color_returns_light_cyan_for_attach() {
        assert_eq!(Action::Attach.color(), Color::LightCyan);
    }

    #[test]
    fn action_color_returns_light_red_for_delete() {
        assert_eq!(Action::Delete.color(), Color::LightRed);
    }

    #[test]
    fn action_highlight_color_returns_dark_green_for_create() {
        assert_eq!(Action::Create.highlight_color(), Color::DarkGreen);
    }

    #[test]
    fn action_highlight_color_returns_dark_green_for_create_with_dir() {
        assert_eq!(Action::CreateWithDir.highlight_color(), Color::DarkGreen);
    }

    #[test]
    fn action_highlight_color_returns_dark_cyan_for_attach() {
        assert_eq!(Action::Attach.highlight_color(), Color::DarkCyan);
    }

    #[test]
    fn action_highlight_color_returns_dark_red_for_delete() {
        assert_eq!(Action::Delete.highlight_color(), Color::DarkRed);
    }

    #[test]
    fn action_display_prune() {
        assert_eq!(Action::Prune.to_string(), "Prune sessions");
    }

    #[test]
    fn action_color_returns_light_red_for_prune() {
        assert_eq!(Action::Prune.color(), Color::LightRed);
    }

    #[test]
    fn action_highlight_color_returns_dark_red_for_prune() {
        assert_eq!(Action::Prune.highlight_color(), Color::DarkRed);
    }
}
