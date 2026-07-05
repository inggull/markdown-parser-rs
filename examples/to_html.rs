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

use std::io::Write;

const THEME: &str = "dark-plus";
const PREFIX: &str = "g-";
const LINE_NUMBER: bool = false;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let highlighter = markdown_parser::Highlighter::build(THEME, PREFIX, LINE_NUMBER)?;
    let markdown = markdown_parser::parse_markdown(std::fs::read_to_string("resources/input.md")?);
    std::fs::write("resources/output.html", markdown.to_html(&highlighter)?)?;
    print!("Do you want to export the CSS file? [Y/n] ");
    std::io::stdout().flush()?;
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("Failed to read buffer");
    if let Some(char) = buf.chars().next() {
        match char {
            'N' | 'n' => buf.clear(),
            _ => {
                let css = highlighter.generate_css()?;
                std::fs::write(format!("resources/{}.css", THEME), format!(
r#".g-code {{
  margin: 1rem 0;
  width: auto;
  padding: 1rem;
  line-height: 100%;
}}

.giallo-l {{
  user-select: text;
}}

.giallo-ln {{
  user-select: none;
  display: inline-block;
  width: 1rem;
  padding: 1px 2em 1px 0;
  color: #808080;
  text-align: right;
}}

{}"#, css
                ))?;
                println!("Exported the CSS file to \"resources/{}.css\"", THEME);
                buf.clear();
            }
        }
    }
    Ok(())
}