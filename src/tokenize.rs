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

use crate::{MdType, parser};

pub fn tokenize(line: &str, buffer: &mut String, code_block: &mut Option<parser::CodeBlock>) -> Option<MdType> {
    // 유형을 분석한다
    if let Some(code_block) = code_block {
        // 코드 블럭 안이라면 코드 블럭이 닫힐 때까지 버퍼를 계속 저장한다.
        if line.starts_with("```") {
            let mut count = 0;
            for char in line.trim_end_matches(char::is_whitespace).chars() {
                if char != '`' {
                    // 코드 블럭이 닫히지 않았다.
                    return None;
                }
                count += 1;
            }
            if count < code_block.count {
                // 코드 블럭이 닫히지 않았다.
                return None;
            }
            // 코드 블럭이 닫혔다면 저장했던 버퍼를 코드 블럭에 저장하고 코드 블럭을 초기화한다.
            return Some(MdType::CodeBlock(buffer.to_owned(), code_block.language.take()));
        } else {
            // 유형을 확정하지 않는다.
            return None;
        }
    }
    let mut chars = line.trim_start().chars();
    if let Some(first_char) = chars.next() {
        match first_char {
            '#' => {
                let mut count = 1;
                for char in chars {
                    match char {
                        '#' => count += 1,
                        ' ' => return Some(MdType::HeadingATX(count, line.trim_matches(|char: char| char.is_whitespace() || char == '#').to_owned())),
                        _ => return None,
                    }
                }
            }
            '=' => {
                for char in chars {
                    if char != '=' {
                        return None;
                    }
                }
                if !buffer.is_empty() {
                    return Some(MdType::HeadingSetext1(buffer.to_owned()));
                }
            }
            '-' => {
                for char in chars {
                    if char != '-' {
                        return None;
                    }
                }
                if !buffer.is_empty() {
                    return Some(MdType::HeadingSetext2(buffer.to_owned()));
                }
            }
            '*' => {
                let mut count = 1;
                for char in chars {
                    match char {
                        '*' => {
                            count += 1;
                        },
                        ' ' => (),
                        _ => return None,
                    }
                }
                if 2 < count {
                    return Some(MdType::HorizontalRule);
                }
            }
            '`' => {
                if line.starts_with("```") {
                    // 코드 블럭의 시작이라면 상태를 전환하고 억음 부호의 개수를 저장한다.
                    let mut count = 0;
                    for (index, char) in line.char_indices() {
                        if char != '`' {
                            *code_block = Some(parser::CodeBlock { count, language: Some(line[index..].trim_matches(char::is_whitespace).to_owned()) });
                            break;
                        }
                        count += 1;
                    }
                    return Some(MdType::CodeBlockStart);
                }
            }
            '>' => (),
            _ => (),
        }
        None
    } else if !buffer.is_empty() {
        // Markdown에서 텍스트 사이의 연속된 줄 바꿈은 HTML에서 단락의 끝으로 취급한다.
        let content = buffer.to_owned();
        buffer.clear();
        Some(MdType::Paragragh(content + line))
    } else {
        // 어떠한 유형도 아닌 연속되는 텍스트로 취급한다.
        None
    }
}