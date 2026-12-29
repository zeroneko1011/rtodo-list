// cli モジュール: コマンドライン引数の定義を担当（clap）

use crate::model::{Priority, SortBy};
use chrono::NaiveDate;
use clap::{Parser, Subcommand};

/// シンプルな CLI タスク管理ツール
#[derive(Parser, Debug)]
#[command(name = "rtodo", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// 利用可能なサブコマンド
#[derive(Subcommand, Debug, PartialEq, Eq)]
pub enum Commands {
    /// 新しいタスクを追加する
    Add {
        /// タスクのタイトル
        title: String,
        /// 優先度（low / medium / high）
        #[arg(short, long, value_enum, default_value_t = Priority::Medium)]
        priority: Priority,
        /// 期限日（例: 2026-12-31）
        #[arg(short, long)]
        due: Option<NaiveDate>,
    },
    /// タスク一覧を表示する（フィルタ指定可）
    List {
        /// 未完了のタスクだけを表示する
        #[arg(long, conflicts_with = "done")]
        pending: bool,
        /// 完了済みのタスクだけを表示する
        #[arg(long, conflicts_with = "pending")]
        done: bool,
        /// 指定した優先度で絞り込む（low / medium / high）
        #[arg(short, long, value_enum)]
        priority: Option<Priority>,
        /// 並び順を指定する（id / priority）
        #[arg(short, long, value_enum, default_value_t = SortBy::Id)]
        sort: SortBy,
    },
    /// キーワードでタスクを検索する
    Search {
        /// 検索キーワード（大文字・小文字を区別しません）
        keyword: String,
    },
    /// 指定した ID のタスクを完了にする
    Done {
        /// 完了にするタスクの ID
        id: u32,
    },
    /// 指定した ID のタスクを削除する
    Delete {
        /// 削除するタスクの ID
        id: u32,
    },
    /// 指定した ID のタスクを編集する
    Edit {
        /// 編集するタスクの ID
        id: u32,
        /// 新しいタイトル
        #[arg(short, long)]
        title: Option<String>,
        /// 新しい優先度（low / medium / high）
        #[arg(short, long, value_enum)]
        priority: Option<Priority>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parse_commands() {
        let cli = Cli::try_parse_from(["rtodo", "add", "Rustを学ぶ", "-p", "high"]).unwrap();
        assert_eq!(
            cli.command,
            Commands::Add {
                title: String::from("Rustを学ぶ"),
                priority: Priority::High,
                due: None,
            }
        );

        let cli_list = Cli::try_parse_from(["rtodo", "list", "--pending", "-p", "high"]).unwrap();
        assert_eq!(
            cli_list.command,
            Commands::List {
                pending: true,
                done: false,
                priority: Some(Priority::High),
                sort: SortBy::Id,
            }
        );

        let cli_search = Cli::try_parse_from(["rtodo", "search", "Rust"]).unwrap();
        assert_eq!(
            cli_search.command,
            Commands::Search {
                keyword: String::from("Rust"),
            }
        );

        let cli_done = Cli::try_parse_from(["rtodo", "done", "3"]).unwrap();
        assert_eq!(cli_done.command, Commands::Done { id: 3 });

        let cli_due =
            Cli::try_parse_from(["rtodo", "add", "期限付き", "-d", "2026-12-31"]).unwrap();
        assert_eq!(
            cli_due.command,
            Commands::Add {
                title: String::from("期限付き"),
                priority: Priority::Medium,
                due: NaiveDate::from_ymd_opt(2026, 12, 31),
            }
        );

        let cli_sort = Cli::try_parse_from(["rtodo", "list", "-s", "priority"]).unwrap();
        assert_eq!(
            cli_sort.command,
            Commands::List {
                pending: false,
                done: false,
                priority: None,
                sort: SortBy::Priority,
            }
        );

        let cli_edit =
            Cli::try_parse_from(["rtodo", "edit", "2", "-t", "変更後", "-p", "low"]).unwrap();
        assert_eq!(
            cli_edit.command,
            Commands::Edit {
                id: 2,
                title: Some(String::from("変更後")),
                priority: Some(Priority::Low),
            }
        );
    }
}
