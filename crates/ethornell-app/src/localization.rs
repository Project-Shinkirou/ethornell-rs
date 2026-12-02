//! Game-local text and font overrides for the embedded frontend.
use crate::TextEncoding;
use ab_glyph::FontArc;
use ethornell_core::{EthornellError, Result};
use std::path::{Component, Path};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DisplayConfiguration {
    pub text_encoding: Option<TextEncoding>,
    /// Game-root-relative font file. An empty path uses the game's font policy.
    pub font_path: String,
    /// Zero-based SFNT/TTC face index.
    pub font_index: u32,
}

impl DisplayConfiguration {
    pub(crate) fn load_font(&self, root: &Path) -> Result<Option<FontArc>> {
        if self.font_path.is_empty() {
            return if self.font_index == 0 {
                Ok(None)
            } else {
                Err(EthornellError::Other("font_index requires font_path".into()))
            };
        }
        let relative = Path::new(&self.font_path);
        if relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
            || self.font_path.contains(':')
            || self.font_path.contains('\0')
        {
            return Err(EthornellError::Other("font_path must be game-root-relative".into()));
        }
        let root = root.canonicalize()?;
        let path = root.join(relative).canonicalize()?;
        if !path.starts_with(&root) || !path.is_file() {
            return Err(EthornellError::Other("font_path does not resolve to a game font file".into()));
        }
        ethornell_render::FontProvider::load_file(&path, self.font_index).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_leaves_game_text_and_font_configuration_in_place() {
        let config = DisplayConfiguration::default();
        assert_eq!(config.text_encoding, None);
        assert!(config.load_font(Path::new("does-not-need-to-exist")).unwrap().is_none());
    }

    #[test]
    fn font_face_and_relative_path_are_explicit() {
        for path in ["../font.ttf", "/font.ttf", "C:/font.ttf"] {
            let config = DisplayConfiguration { font_path: path.into(), ..Default::default() };
            assert!(config.load_font(Path::new(".")).is_err());
        }
        let config = DisplayConfiguration { font_index: 1, ..Default::default() };
        assert!(config.load_font(Path::new(".")).is_err());
    }
}
