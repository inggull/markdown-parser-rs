# 마크다운 문법

## 문단

문단은 빈 줄로 구분한다.

둘 째 문단

셋 째 문단

## 개행

개행 문자가 없으면
띄어쓰기로 취급한다.  
개행 문자는 `띄어쓰기 두 번` 또는 `\`이다.\
이어지는 문장  

## 목록

* 순서 없는 목록\
  이어지는 문장
* 순서 없는 목록\
  이어지는 문장
* 순서 없는 목록\
  이어지는 문장

1. 순서 있는 목록\
  이어지는 문장
2. 순서 있는 목록\
  이어지는 문장
3. 순서 있는 목록\
  이어지는 문장

## 강조

*기울어진*\
**굵은**\
***굵고 기울어진***\
__밑줄__\
~~취소선~~\
__***굵고 기울어진 밑줄***__\
~~***굵고 기울어진 취초선***~~

## 코드

너 정말 `핵심`을 찔렀어!\
Python에서는 `print("Hello, world!")`\
JavaScript에서는 `console.log("Hello, world!");`\
C에서는 `printf("Hello, world!\n");`\
C++에서는 `std::cout << "Hello, world!\n";`\
Rust에서는 `println!("Hello, world!");`

## 코드 블럭 with `giallo`

```cpp
#include <iostream>

int main() {
    std::cout << "Hello, world!\n";
    return 0;
}
```

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");
    Ok(())
}
```

## 링크

[markdown](https://daringfireball.net/projects/markdown/ "Title")

## 그림

![Alt](./markdown.png "Title")

## 링크 + 그림

[![Alt](./markdown.png "Title")](https://daringfireball.net/projects/markdown/ "Title")

## 가로줄

***
* * *
*****

## Inline HTML

<blockquote>
  "좋은 프로그래머 대부분은 돈이나 대중에게 받을 찬사를 기대하고 프로그래밍을 하지 않고 프로그래밍이 재미 있어서 한다."
</blockquote>
- Linus Torvalds

<blockquote>
  "작동하지 않는 코드를 고치느라 밤을 새우지 마라. 대신 일단 잠을 자고 나면 내일 아침에는 문제의 원인이 명확히 보일 것이다."
</blockquote>
- Andrew Hunt & David Thomas

<blockquote>
  "가장 효과적인 디버깅 도구는 여전히 신중한 생각과 적절한 위치에 삽입된 출력문(print)이다."
</blockquote>
- Brian Kernighan

<table>
  <tr><td>1</td><td>2</td><td>3</td></tr>
  <tr><td>4</td><td>5</td><td>6</td></tr>
  <tr><td>7</td><td>8</td><td>9</td></tr>
</table>
