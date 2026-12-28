// エントリーポイント: 各モジュール（cli / model / storage）をつなぎ合わせる

mod cli;
mod model;
mod storage;

use clap::Parser;
use cli::{Cli, Commands};
use model::{Task, TaskList, sort_tasks};
use std::path::Path;
use storage::{AppResult, load_tasks, save_tasks};

const DATA_FILE: &str = "tasks.json";

/// タスク参照スライスを Display トレイトを使って整形文字列に変換する
fn format_tasks(tasks: &[&Task], empty_message: &str) -> String {
    if tasks.is_empty() {
        String::from(empty_message)
    } else {
        tasks
            .iter()
            .map(|task| task.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// パース済みのコマンドを実行し、表示用メッセージを返す
fn run_command(task_list: &mut TaskList, command: Commands) -> String {
    match command {
        Commands::Add {
            title,
            priority,
            due,
        } => {
            let id = task_list.add_with_due(title, priority, due);
            format!("タスクを追加しました(ID: {id})")
        }
        Commands::List {
            pending,
            done,
            priority,
            sort,
        } => {
            let mut tasks = task_list.filter(pending, done, priority);
            sort_tasks(&mut tasks, sort);
            format_tasks(&tasks, "タスクはありません")
        }
        Commands::Search { keyword } => {
            let tasks = task_list.search(&keyword);
            format_tasks(&tasks, "該当するタスクはありません")
        }
        Commands::Done { id } => {
            if task_list.complete(id) {
                format!("タスク {id} を完了にしました")
            } else {
                format!("ID {id} のタスクが見つかりません")
            }
        }
        Commands::Delete { id } => {
            if task_list.delete(id) {
                format!("タスク {id} を削除しました")
            } else {
                format!("ID {id} のタスクが見つかりません")
            }
        }
        Commands::Edit {
            id,
            title,
            priority,
        } => {
            if title.is_none() && priority.is_none() {
                return String::from("--title または --priority のどちらかを指定してください");
            }
            if task_list.edit(id, title, priority) {
                format!("タスク {id} を更新しました")
            } else {
                format!("ID {id} のタスクが見つかりません")
            }
        }
    }
}

/// 読み込み → コマンド実行 → 必要なら保存
fn run_app(cli: Cli, path: &Path) -> AppResult<String> {
    let mut task_list = load_tasks(path)?;
    let should_save = !matches!(cli.command, Commands::List { .. } | Commands::Search { .. });
    let output = run_command(&mut task_list, cli.command);

    if should_save {
        save_tasks(path, &task_list)?;
    }

    Ok(output)
}

fn main() {
    let cli = Cli::parse();
    let path = Path::new(DATA_FILE);

    match run_app(cli, path) {
        Ok(output) => println!("{output}"),
        Err(e) => {
            eprintln!("エラーが発生しました: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Priority, SortBy};

    #[test]
    fn test_run_command_flow() {
        let mut list = TaskList::new();

        let empty_msg = run_command(
            &mut list,
            Commands::List {
                pending: false,
                done: false,
                priority: None,
                sort: SortBy::Id,
            },
        );
        assert!(empty_msg.contains("ありません"));

        let add_msg = run_command(
            &mut list,
            Commands::Add {
                title: String::from("CLIを作る"),
                priority: Priority::High,
                due: None,
            },
        );
        assert!(add_msg.contains("1"));

        let list_msg = run_command(
            &mut list,
            Commands::List {
                pending: true,
                done: false,
                priority: Some(Priority::High),
                sort: SortBy::Id,
            },
        );
        assert!(list_msg.contains("CLIを作る"));
        assert!(list_msg.contains("HIGH"));

        let search_msg = run_command(
            &mut list,
            Commands::Search {
                keyword: String::from("cli"),
            },
        );
        assert!(search_msg.contains("CLIを作る"));

        let done_ok = run_command(&mut list, Commands::Done { id: 1 });
        assert!(done_ok.contains("完了"));
        let done_ng = run_command(&mut list, Commands::Done { id: 99 });
        assert!(done_ng.contains("見つかりません"));

        let del_ok = run_command(&mut list, Commands::Delete { id: 1 });
        assert!(del_ok.contains("削除"));
        assert!(list.list().is_empty());
    }
}
