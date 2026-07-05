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

use crate::{MdType, tokenize::tokenize, format::format, highlighter::{Highlighter, Error}};

pub struct CodeBlock {
    pub count: isize,
    pub language: Option<String>,
}

pub struct MdTokens {
    tokens: Vec<MdType>,
}

impl MdTokens {
    pub fn to_html(&self, highlighter: &Highlighter) -> Result<String, Error> {
        let mut html = String::new();
        for token in &self.tokens {
            // 유형에 따라 HTML 문자열에 추가한다.
            match token {
                MdType::HeadingATX(count, content) => html.push_str(&format!("<h{count} id=\"{}\">{}</h{count}>\n", content.replace(' ', "_"), format(content))),
                MdType::HeadingSetext1(content) => html.push_str(&format!("<h1>{}<hr></h1>\n", format(content))),
                MdType::HeadingSetext2(content) => html.push_str(&format!("<h2>{}<hr></h2>\n", format(content))),
                MdType::HorizontalRule => html.push_str("<hr>\n"),
                MdType::Paragragh(content) => html.push_str(&format!("<p>{}</p>\n", format(content))),
                MdType::CodeBlock(content, language) => {
                    html.push_str(&highlighter.highlight(content, language.as_ref().unwrap_or(&"".to_owned()))?);
                    html.push('\n');
                },
                MdType::CodeBlockStart => (),
            }
        }
        Ok(html)
    }
}

pub fn parse_markdown(markdown: String) -> MdTokens {
    let mut tokens = Vec::new();
    let mut buffer = String::new();
    let mut code_block = None;
    for line in markdown.lines() {
        // 유형 분석 이후 유형이 확정되었다면 유형에 따라 문자열을 저장한다.
        if let Some(token) = tokenize(line, &mut buffer, &mut code_block) {
            // 유형이 확정된 경우
            match token {
                MdType::HeadingATX(_, _) | MdType::HorizontalRule | MdType::CodeBlockStart => {
                    // 저장한 문자열이 남아 있다면 단락으로 우선 처리하여 버퍼를 비운다.
                    if !buffer.is_empty() {
                        tokens.push(MdType::Paragragh(buffer.to_owned()));
                    }
                },
                MdType::CodeBlock(_, _) => code_block = None,
                _ => (),
            }
            buffer.clear();
            tokens.push(token);
        } else if !line.is_empty() || code_block.is_some() {
            // 유형이 확정되지 않았고 줄에 문자열이 존재하거나 코드 블럭 안일 경우 줄 바꿈을 추가하여 버퍼에 저장한다.
            buffer.push_str(line);
            buffer.push('\n');
        }
    }
    // 파일의 끝에 도달했을 경우
    if !buffer.is_empty() {
        // 버퍼에 저장한 문자열이 남아 있고,
        if let Some(mut code_block) = code_block {
            // 코드 블럭 안이라면 남은 버퍼를 코드 블럭으로 처리한다.
            tokens.push(MdType::CodeBlock(buffer, code_block.language.take()));
        } else {
            // 코드 블럭 안이 아니라면 남은 버퍼를 단락으로 처리한다.
            tokens.push(MdType::Paragragh(buffer));
        }
    }
    MdTokens { tokens }
}