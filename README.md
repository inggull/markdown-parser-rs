# markdown-parser-rs

마크다운 문서를 파싱하는 러스트 라이브러리입니다.

## 기능

### 구현된 문법

* 제목
* 문단
* 개행
* 목록
* 강조
* 코드
* 코드 블럭 with `giallo`
* 링크
* 그림
* 가로줄
* Inline HTML

### 미구현 문법

* 다중 목록
* 특수 문자 자동 변환
* 들여 쓰는 코드 블럭
* 자동 링크
* 참조 링크
* 인용
* 표

## Example

```rust
use std::io::Write;

const THEME: &str = "one-dark-pro";
const PREFIX: &str = "g-";
const LINE_NUMBER: bool = false;

fn main() {
    let highlighter = markdown_parser::Highlighter::build(THEME, PREFIX, LINE_NUMBER)?;
    let markdown = markdown_parser::parse_markdown(std::fs::read_to_string("resources/input.md")?);
    std::fs::write("resources/output.html", markdown.to_html(&highlighter)?)?;
}
```
