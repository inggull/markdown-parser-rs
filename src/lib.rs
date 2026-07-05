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

mod parser;
mod tokenize;
mod format;
mod highlighter;

enum MdType {
    HeadingATX(isize, String),
    HeadingSetext1(String),
    HeadingSetext2(String),
    HorizontalRule,
    Paragragh(String),
    CodeBlockStart,
    CodeBlock(String, Option<String>),
}

pub use parser::parse_markdown;
pub use highlighter::Highlighter;