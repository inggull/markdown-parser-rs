// Copyright 2025 Junseop Weon

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at

//     http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub use giallo::Error;
use giallo::{Registry, HighlightOptions, ThemeVariant, HtmlRenderer, RenderOptions};

pub struct Highlighter {
    registry: Registry,
    renderer: HtmlRenderer,
    render_options: RenderOptions,
    theme: String,
    prefix: String,
}

impl Highlighter {
    pub fn build(theme: &str, prefix: &str, line_number: bool) -> Result<Self, Error> {
        let mut registry = Registry::builtin()?;
        registry.link_grammars();
        let renderer = HtmlRenderer {
            css_class_prefix: Some(prefix.to_owned()),
            ..Default::default()
        };
        let render_options = RenderOptions {
            show_line_numbers: line_number,
            ..Default::default()
        };
        Ok(Self { registry, renderer, render_options, theme: theme.to_owned(), prefix: prefix.to_owned() })
    }

    pub fn highlight(&self, code: &str, language: &str) -> Result<String, Error> {
        let options = HighlightOptions::new(language, ThemeVariant::Single(&self.theme));
        let highlighted = self.registry.highlight(&code, &options)?;
        Ok(self.renderer.render(&highlighted, &self.render_options))
    }

    pub fn generate_css(&self) -> Result<String, giallo::Error> {
        self.registry.generate_css(&self.theme, &self.prefix)
    }
}