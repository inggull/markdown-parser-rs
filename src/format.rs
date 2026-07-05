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

pub fn format(buffer: &str) -> String {
    let mut conv_buffer = format_list(buffer);
    conv_buffer = format_link_or_img(&conv_buffer);
    conv_buffer = format_emphasis(&conv_buffer);
    format_line_break(&conv_buffer)
}

fn format_list(buffer: &str) -> String {
    let mut conv_buffer = String::new();
    let mut is_ul_opened = false;
    let mut is_ol_opened = false;
    for mut line in buffer.lines() {
        if line.starts_with("* ") {
            // 순서 없는 리스트
            if is_ol_opened {
                // 이미 순서 있는 리스트를 초기화한 경우 순서 없는 리스트를 먼저 닫는다
                conv_buffer.push_str("</li></ol>");
                is_ol_opened = false;
            }
            if !is_ul_opened {
                // 리스트를 초기화한다
                conv_buffer.push_str("<ul>");
                is_ul_opened = true;
            } else {
                // 순서 없는 리스트가 열려 있을 경우 리스트를 닫는다
                conv_buffer.push_str("</li>");
            }
            conv_buffer.push_str("<li>");
            // "* "를 제거한다
            line = &line[2..];
        } else if line.starts_with(char::is_numeric) && line.trim_start_matches(char::is_numeric).starts_with(". ") {
            // 순서 있는 리스트
            if is_ul_opened {
                // 이미 순서 없는 리스트를 초기화한 경우 순서 없는 리스트를 먼저 닫는다
                conv_buffer.push_str("</li></ul>");
                is_ul_opened = false;
            }
            if !is_ol_opened {
                // 리스트를 초기화한다
                conv_buffer.push_str("<ol>");
                is_ol_opened = true;
            } else {
                // 순서 있는 리스트가 열려 있을 경우 리스트를 닫는다
                conv_buffer.push_str("</li>");
            }
            conv_buffer.push_str("<li>");
            // "N. "를 제거한다
            line = &line.trim_start_matches(char::is_numeric)[2..];
        }
        conv_buffer.push_str(line);
        conv_buffer.push('\n');
    }
    if is_ul_opened {
        // 순서 없는 리스트가 초기화된 경우 리스트를 닫는다
        conv_buffer.push_str("</li></ul>");
    } else if is_ol_opened {
        // 순서 있는 리스트가 초기화된 경우 리스트를 닫는다
        conv_buffer.push_str("</li></ol>");
    }
    conv_buffer
}

fn format_link_or_img(buffer: &str) -> String {
    let mut buffer_len;
    let mut conv_buffer = buffer.to_owned();
    let mut is_opened;
    let mut first_syntax_start = 0;
    let mut start = 0;
    let mut end = 0;
    let mut is_closed;
    let mut pos = Some(0);
    while let Some(mut start_pos) = pos {
        buffer_len = conv_buffer.len();
        is_opened  = false;
        is_closed  = false;
        // 대체 텍스트를 확인한다
        for (index, byte) in conv_buffer[start_pos..].bytes().enumerate() {
            match byte {
                b'[' => {
                    // 새로운 구문 시작 지점을 갱신한다
                    start = start_pos + index;
                    if !is_opened {
                        // 최초의 구문 시작 지점을 저장한다
                        first_syntax_start = start;
                        is_opened = true;
                    }
                }
                b']' => if is_opened {
                    end = start_pos + index;
                    is_closed = true;
                    break;
                }
                _ => (),
            }
        }
        if !is_closed || buffer_len < end + 2 {
            // 대체 텍스트 부분이 문법에 맞지 않는 경우
            pos = None;
            continue;
        }
        // 문법에 맞다면 구문 시작 지점과 내용을 저장한다
        let mut syntax_start = start;
        let alt = &conv_buffer[start + 1..end];
        // 링크를 확인한다
        is_opened = false;
        is_closed = false;
        start_pos = end + 1;
        for (index, byte) in conv_buffer[start_pos..].bytes().enumerate() {
            match byte {
                b'(' => if !is_opened {
                    start = start_pos + index;
                    is_opened = true;
                }
                b')' => if is_opened {
                    end = start_pos + index;
                    is_closed = true;
                    break;
                }
                _ => {
                    if !is_opened {
                        break;
                    }
                },
            }
        }
        if !is_closed || buffer_len < end + 2  {
            // 링크 부분이 문법에 맞지 않는 경우
            pos = None;
            continue;
        }
        // 문법에 맞다면 구문 종료 지점을 저장한다
        let syntax_end = end;
        // 설명 유무를 확인한다
        is_opened = false;
        is_closed = false;
        let mut is_link_closed = false;
        let mut description_start = 0;
        let mut description_end = 0;
        start_pos = start + 1;
        for (index, byte) in conv_buffer[start_pos..end].bytes().enumerate() {
            match byte {
                b' ' => {
                    if !is_link_closed {
                        end = start_pos + index;
                        is_link_closed = true;
                    }
                },
                b'"' => {
                    if !is_link_closed {
                        break;
                    } else if !is_opened {
                        description_start = start_pos + index;
                        is_opened = true;
                    } else if is_opened {
                        description_end = start_pos + index;
                        is_closed = true;
                    }
                }
                _ => {
                    if (is_link_closed && !is_opened) || is_closed {
                        is_link_closed = false;
                        break;
                    }
                },
            }
        }
        if !is_link_closed && !is_opened {
            // 설명이 없는 경우
            is_link_closed = true;
        }
        if !is_link_closed || (is_opened && !is_closed) {
            // 링크 부분이 문법에 맞지 않는 경우
            pos = None;
            continue;
        }
        // 문법에 맞다면 링크인지 이미지인지 그리고 설명 유무에 따라서 HTML 서식으로 변환한다
        if 0 < syntax_start && conv_buffer.as_bytes()[syntax_start - 1] == b'!' {
            // 이미지 유형인 경우
            syntax_start -= 1;
            if is_closed {
                // 설명이 있는 경우
                conv_buffer = format!("{}<img src=\"{}\" title=\"{}\" alt=\"{}\">{}", &conv_buffer[..syntax_start], &conv_buffer[start + 1..end], &conv_buffer[description_start + 1..description_end], alt, &conv_buffer[syntax_end + 1..]);
            } else {
                // 설명이 없는 경우
                conv_buffer = format!("{}<img src=\"{}\" alt=\"{}\">{}", &conv_buffer[..syntax_start], &conv_buffer[start + 1..end], alt, &conv_buffer[syntax_end + 1..]);
            }
        } else {
            // 링크 유형인 경우
            if is_closed {
                // 설명이 있는 경우
                conv_buffer = format!("{}<a href=\"{}\" title=\"{}\">{}</a>{}", &conv_buffer[..syntax_start], &conv_buffer[start + 1..end], &conv_buffer[description_start + 1..description_end], alt, &conv_buffer[syntax_end + 1..]);
            } else {
                // 설명이 없는 경우
                conv_buffer = format!("{}<a href=\"{}\">{}</a>{}", &conv_buffer[..syntax_start], &conv_buffer[start + 1..end], alt, &conv_buffer[syntax_end + 1..]);
            }
        }
        pos = Some(first_syntax_start);
    }
    conv_buffer
}

fn format_emphasis(buffer: &str) -> String {
    let mut conv_buffer = buffer.to_owned();
    let mut syntax;
    let mut first_syntax_count;
    let mut is_first_done;
    let mut start = 0;
    let mut end = 0;
    let mut second_syntax_count;
    let mut pos = Some(0);
    while let Some(start_pos) = pos {
        syntax = 0;
        first_syntax_count = 0;
        is_first_done = false;
        second_syntax_count = 0;
        for (index, byte) in conv_buffer[start_pos..].bytes().enumerate() {
            match byte {
                b'*' | b'~' | b'_' | b'`' if syntax == 0 || syntax == byte => {
                    if 0 < second_syntax_count {
                        second_syntax_count += 1;
                    } else if is_first_done {
                        end = index + start_pos;
                        second_syntax_count = 1;
                    } else if 0 < first_syntax_count {
                        first_syntax_count += 1;
                    } else {
                        // 구문 유형이 결정된다
                        syntax = byte;
                        first_syntax_count = 1;
                    }
                }
                _ => {
                    if 0 < second_syntax_count {
                        break;
                    } else if !is_first_done && 0 < first_syntax_count {
                        start = index + start_pos;
                        is_first_done = true;
                    }
                }
            }
        }
        if 0 < second_syntax_count {
            // 구문이 쌍을 이룬 경우
            let count;
            if first_syntax_count <= second_syntax_count {
                count = first_syntax_count;
            } else {
                count = second_syntax_count;
            }
            if (syntax == b'~' || syntax == b'_') && count == 1 {
                // 구문이 조건에 맞지 않는 경우
                pos = Some(start);
            } else {
                match syntax {
                    b'*' => {
                        match count {
                            1 => conv_buffer = format!("{}<em>{}</em>{}", &conv_buffer[..start - count], &conv_buffer[start..end], &conv_buffer[end + count..]),
                            2 => conv_buffer = format!("{}<strong>{}</strong>{}", &conv_buffer[..start - count], &conv_buffer[start..end], &conv_buffer[end + count..]),
                            _ => conv_buffer = format!("{}<strong><em>{}</em></strong>{}", &conv_buffer[..start - count], &conv_buffer[start..end], &conv_buffer[end + count..]),
                        }
                    }
                    b'~' => conv_buffer = format!("{}<s>{}</s>{}", &conv_buffer[..start - count], &conv_buffer[start..end], &conv_buffer[end + count..]),
                    b'_' => conv_buffer = format!("{}<u>{}</u>{}", &conv_buffer[..start - count], &conv_buffer[start..end], &conv_buffer[end + count..]),
                    b'`' => conv_buffer = format!("{}<code class=\"inline\">{}</code>{}", &conv_buffer[..start - count], &conv_buffer[start..end], &conv_buffer[end + count..]),
                    _ => unreachable!(),
                }
                pos = Some(start - first_syntax_count);
            }
        } else if is_first_done {
            // 구문이 쌍을 이루지 못한 경우
            pos = Some(start);
        } else {
            // 분석할 구문이 남지 않은 경우
            pos = None;
        }
    }
    conv_buffer
}

fn format_line_break(buffer: &str) -> String {
    let mut conv_buffer = String::new();
    let lines = buffer.lines().collect::<Vec<&str>>();
    for line in &lines[0..lines.len() - 1] {
        if line.ends_with("  ") {
            // 줄 바꿈으로 인식한다
            conv_buffer.push_str(&line[..line.len() - 2].trim());
            conv_buffer.push_str("<br>");
        } else if line.ends_with('\\') {
            // 줄 바꿈으로 인식한다
            conv_buffer.push_str(&line[..line.len() - 1].trim());
            conv_buffer.push_str("<br>");
        } else {
            // 띄어쓰기로 인식한다
            conv_buffer.push_str(line.trim());
            conv_buffer.push(' ');
        }
    }
    conv_buffer.push_str(&lines[lines.len() - 1].trim());
    conv_buffer
}