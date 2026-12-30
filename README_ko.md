<p align="center">
  <h1 align="center">review-bingo</h1>
  <p align="center"><strong>코드 리뷰를 빙고 게임으로.</strong></p>
  <p align="center"><a href="https://crates.io/crates/review-bingo"><img src="https://img.shields.io/crates/v/review-bingo.svg" alt="crates.io"></a></p>
</p>

[English](README.md) | **한국어**

> 코드 리뷰 단골 멘트로 빙고판을 만들어주는 CLI.
> 파일은 하나도 수정하지 않고, 리뷰도 하나도 쓰지 않으며, 기분만 상하지 않습니다.

![demo](demo.gif)

PR 설명에 빙고판을 붙여두고, 리뷰어가 아래 문장들을 말할 때마다 한 칸씩 지워보세요.

## 빠른 시작

```bash
cargo install review-bingo    # 또는: cargo install --path .

review-bingo                  # 새로운 빙고판
review-bingo --seed 42        # 같은 판 다시 보기
review-bingo --style ai       # AI 코드 리뷰 버전
review-bingo --markdown       # PR / 이슈에 바로 붙이기
```

## 실제 리뷰와 함께 플레이

리뷰 텍스트를 표준 입력으로 넣으면 자동으로 칸이 체크됩니다:

```bash
gh pr view 123 --comments | review-bingo --check
cat review.txt | review-bingo --seed 42 --check
```

가로·세로·대각선이 완성되면 `🎉 BINGO!`가 출력됩니다.

## 옵션

| 플래그 | 설명 |
| --- | --- |
| `--style <classic\|ai>` | 문구 세트 (기본값: `classic`) |
| `--seed <N>` | 동일한 빙고판 재현 |
| `--markdown` | GitHub 마크다운 표로 출력 |
| `--check` | 표준 입력의 리뷰 텍스트에서 체크 |
| `--list` | 세트의 모든 문구 출력 |
| `-h, --help` | 도움말 |

## 기여하기

가장 좋은 기여는 새 단골 멘트 추가입니다. `src/main.rs`의 `CLASSIC` 또는 `AI`에 한 줄 넣고 PR을 열어주세요. 단, 실제 리뷰에서 받아본 문장이어야 합니다.

```bash
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

## 라이선스

MIT — [LICENSE](LICENSE) 참고.
