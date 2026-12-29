# rtodo — Rust 学習用 CLI タスク管理ツール

Rust 入門プロジェクトとして作成した、コマンドラインで使えるシンプルなタスク管理ツールです。
登録したタスクはローカルの `tasks.json` に自動保存されます。

## 使い方

### 開発中に実行する場合（`cargo run`）

```powershell
# ヘルプを表示
cargo run -- --help

# タスクを追加（優先度: low / medium / high、省略時は medium）
cargo run -- add "買い物に行く"
cargo run -- add "Rustを復習する" --priority high
cargo run -- add "年越しそばを買う" --priority high --due 2026-12-31

# タスク一覧を表示
cargo run -- list
cargo run -- list --pending           # 未完了のみ
cargo run -- list --done              # 完了済みのみ
cargo run -- list --priority high     # 優先度で絞り込み
cargo run -- list --sort priority     # 優先度の高い順(HIGH -> MED -> LOW)
cargo run -- list --sort id           # IDの小さい順（デフォルト）

# キーワード検索（大文字・小文字を区別しない）
cargo run -- search "rust"

# タスクを完了にする
cargo run -- done 1

# タスクを削除する
cargo run -- delete 1

# タスクを編集する
cargo run -- edit 1 --title "新しいタイトル"
cargo run -- edit 1 --priority high
cargo run -- edit 1 --title "両方まとめて変更" --priority low
```

### 完成した実行ファイル（`.exe`）を直接使う場合

```powershell
cargo build --release
.\target\release\rtodo.exe --help
.\target\release\rtodo.exe list
```

## ファイル構成

| ファイル | 役割 |
| :--- | :--- |
| `Cargo.toml` | プロジェクト名や使う外部ライブラリ（クレート）の設定 |
| `src/main.rs` | アプリ全体の入口（各ファイルを呼び出して実行する） |
| `src/cli.rs` | コマンドやオプション引数の定義（`clap` を使用） |
| `src/model.rs` | タスクのデータ構造（`Task` / `Priority` / `TaskList`）と検索・絞り込み |
| `src/storage.rs` | `tasks.json` への保存・読み込みとエラー処理（`serde` を使用） |

## よく使う Cargo コマンドまとめ

| コマンド | 役割 |
| :--- | :--- |
| `cargo check` | 実行ファイルを作らず、文法エラーだけ素早く確認する |
| `cargo run -- <引数>` | ビルドしてそのまま実行する |
| `cargo test` | 自動テスト（`#[test]`）をすべて実行する |
| `cargo fmt` | コードのインデントや空白をきれいに自動整形する |
| `cargo clippy` | より良い書き方や不要なコードを指摘してくれるチェックツール |
| `cargo build --release` | 最適化された本番用の実行ファイル（`target/release/`）を作る |

## このプロジェクトで学んだ Rust の基本メモ

* **`struct`（構造体）と `enum`（列挙型）**：データのまとまりや選択肢を型として定義できる。
* **不変と可変（`&self` と `&mut self`）**：Rust はデフォルトで書き換え禁止。書き換えるときだけ `mut` を付ける。
* **マクロ（`!` が付くもの）**：`println!` や `format!` など、末尾に `!` が付くものは通常の関数ではなくマクロ。
* **`Option` と `Result`**：値がないかもしれないときは `Option`、失敗するかもしれないときは `Result` で安全に扱う（`?` でエラーを呼び出し元へ渡せる）。
* **トレイト（`Display` 等）**：型に共通の振る舞い（「文字列として表示できる」など）を追加する仕組み。
* **イテレータ（`.iter().filter(...).collect()`）**：リストを順番に処理して絞り込みや変換ができる。

## Git のよく使うコマンド

```powershell
# 0. 変更されたファイルを確認（任意）
git status

# 1. 変更をすべてコミット対象に登録する（ステージング）
git add .

# 2. コミット（手元の履歴に記録する）
git commit -m "任意のコメント"

# 3. GitHub へ送信（プッシュ）する
git push -u origin master
```

```