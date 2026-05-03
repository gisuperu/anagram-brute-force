# anagram-brute-force

正規表現に近い **パターン記法** を渡すと、そのパターンに一致する文字列を列挙する Rust 製 CLI です。インストール後のコマンド名は **`abf`** です。

## ドキュメント

| 文書 | 内容 |
|------|------|
| [仕様 (`docs/spec.md`)](docs/spec.md) | 目的、CLI、入出力、非機能要件、参照クレート |
| [パターン記法 (`docs/format-language.md`)](docs/format-language.md) | 記法の位置づけ（正規表現ベース・詳細は今後追記） |

## 必要条件

- Rust（エディション 2024 が使えるツールチェーン）

## Formatter / Linter

- 保存時 formatter: `.vscode/settings.json` で Rust の `formatOnSave` を有効化済み
- commit時 formatter/linter: `.githooks/pre-commit` で `cargo fmt --check` と `cargo clippy -D warnings` を実行

### Git hook の有効化（初回のみ）

```bash
git config core.hooksPath .githooks
chmod +x .githooks/pre-commit scripts/pre-commit.sh
```

## ビルドと実行

```bash
cargo build --release
```

開発時:

```bash
cargo run -- '<pattern>'
```

リリースバイナリは `target/release/abf` に出力されます。

## 使い方（概要）

```text
abf <PATTERN>
```

`<PATTERN>` の正確な文法は [docs/format-language.md](docs/format-language.md) で定義します（現状は「正規表現をベースにした記法」としてプレースホルダのみ）。

## ライセンス

未設定です。公開時は `Cargo.toml` の `license` とリポジトリ内のライセンス表記を揃えてください。
