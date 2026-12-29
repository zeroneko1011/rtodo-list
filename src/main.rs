// エントリーポイント: 各モジュール（cli / model / storage）をつなぎ合わせる

mod cli;
mod interactive;
mod model;
mod storage;

use clap::Parser;
use cli::{Cli, Commands};
use model::{Task, TaskList, sort_tasks};
use std::path::Path;
use storage::{AppResult, default_data_path, load_tasks, save_tasks};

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

/// パース済みのコマンドを実行し、(表示用メッセージ, データが変更されたか) を返す
fn run_command(task_list: &mut TaskList, command: Commands) -> (String, bool) {
    match command {
        Commands::Add {
            title,
            priority,
            due,
        } => {
            if title.trim().is_empty() {
                return (String::from("タイトルが空のため追加できません"), false);
            }
            let id = task_list.add_with_due(title, priority, due);
            (format!("タスクを追加しました(ID: {id})"), true)
        }
        Commands::List {
            pending,
            done,
            priority,
            sort,
        } => {
            let mut tasks = task_list.filter(pending, done, priority);
            sort_tasks(&mut tasks, sort);
            (format_tasks(&tasks, "タスクはありません"), false)
        }
        Commands::Search { keyword } => {
            let tasks = task_list.search(&keyword);
            (format_tasks(&tasks, "該当するタスクはありません"), false)
        }
        Commands::Done { id } => {
            if task_list.complete(id) {
                (format!("タスク {id} を完了にしました"), true)
            } else {
                (format!("ID {id} のタスクが見つかりません"), false)
            }
        }
        Commands::Delete { id } => {
            if task_list.delete(id) {
                (format!("タスク {id} を削除しました"), true)
            } else {
                (format!("ID {id} のタスクが見つかりません"), false)
            }
        }
        Commands::Edit {
            id,
            title,
            priority,
        } => {
            if title.is_none() && priority.is_none() {
                return (
                    String::from("--title または --priority のどちらかを指定してください"),
                    false,
                );
            }
            if let Some(t) = &title
                && t.trim().is_empty()
            {
                return (String::from("タイトルが空のため更新できません"), false);
            }
            if task_list.edit(id, title, priority) {
                (format!("タスク {id} を更新しました"), true)
            } else {
                (format!("ID {id} のタスクが見つかりません"), false)
            }
        }
    }
}

/// 読み込み→コマンド実行→変更があった時だけ保存
fn run_app(cli: Cli, path: &Path) -> AppResult<String> {
    let mut task_list = load_tasks(path)?;
    let (output, changed) = run_command(&mut task_list, cli.command);

    if changed {
        save_tasks(path, &task_list)?;
    }

    Ok(output)
}

fn main() {
    let path = default_data_path();

    //引数なし（ダブル8クリックや('cargo run'単体)なら対話メニューを起動
    if std::env::args_os().len() <= 1 {
        if let Err(e) = interactive::run_interactive(&path) {
            eprintln!("エラーが発生しました: {e}");
            std::process::exit(1);
        }
        return;
    }

    let cli = Cli::parse();
    match run_app(cli, &path) {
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

        let (empty_msg, changed) = run_command(
            &mut list,
            Commands::List {
                pending: false,
                done: false,
                priority: None,
                sort: SortBy::Id,
            },
        );
        assert!(empty_msg.contains("ありません"));
        assert!(!changed);

        // 空タイトルは追加されない
        let (blank_msg, changed) = run_command(
            &mut list,
            Commands::Add {
                title: String::from("   "),
                priority: Priority::Medium,
                due: None,
            },
        );
        assert!(blank_msg.contains("空"));
        assert!(!changed);

        let (add_msg, changed) = run_command(
            &mut list,
            Commands::Add {
                title: String::from("CLIを作る"),
                priority: Priority::High,
                due: None,
            },
        );
        assert!(add_msg.contains("1"));
        assert!(changed);

        let (list_msg, changed) = run_command(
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
        assert!(!changed);

        let (search_msg, changed) = run_command(
            &mut list,
            Commands::Search {
                keyword: String::from("cli"),
            },
        );
        assert!(search_msg.contains("CLIを作る"));
        assert!(!changed);

        let (done_ok, changed) = run_command(&mut list, Commands::Done { id: 1 });
        assert!(done_ok.contains("完了"));
        assert!(changed);

        let (done_ng, changed) = run_command(&mut list, Commands::Done { id: 99 });
        assert!(done_ng.contains("見つかりません"));
        assert!(!changed);

        let (del_ok, changed) = run_command(&mut list, Commands::Delete { id: 1 });
        assert!(del_ok.contains("削除"));
        assert!(changed);
        assert!(list.list().is_empty());
    }

    #[test]
    fn test_run_app_saves_only_when_changed() {
        let path = std::env::temp_dir().join("rtodo_test_run_app.json");
        let _ = std::fs::remove_file(&path);

        // 存在しない ID の done ではファイルが作られない
        let cli_ng = Cli::try_parse_from(["rtodo", "done", "99"]).unwrap();
        let msg = run_app(cli_ng, &path).unwrap();
        assert!(msg.contains("見つかりません"));
        assert!(!path.exists());

        // add するとファイルが作られて保存される
        let cli_add = Cli::try_parse_from(["rtodo", "add", "通しテスト"]).unwrap();
        run_app(cli_add, &path).unwrap();
        assert!(path.exists());

        // 次の list で保存した内容が読み込める
        let cli_list = Cli::try_parse_from(["rtodo", "list"]).unwrap();
        let list_msg = run_app(cli_list, &path).unwrap();
        assert!(list_msg.contains("通しテスト"));

        let _ = std::fs::remove_file(&path);
    }
}
