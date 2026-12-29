// interactiveモジュール：ダブルクリック起動時の対話メニュー

use crate::model::{Priority, SortBy, sort_tasks};
use crate::storage::{AppResult, load_tasks, save_tasks};
use chrono::NaiveDate;
use std::io::{self, Write};
use std::path::Path;

/// 質問を表示し、ユーザーの1行入力を受け付け
fn prompt(label: &str) -> io::Result<String> {
    print!("{label}");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

/// 入力文字()(h / m / l など)をPriorityに変換する
fn parse_priority(input: &str) -> Option<Priority> {
    match input.to_lowercase().as_str() {
        "l" | "low" => Some(Priority::Low),
        "m" | "med" | "medium" => Some(Priority::Medium),
        "h" | "high" => Some(Priority::High),
        _ => None,
    }
}

pub fn run_interactive(path: &Path) -> AppResult<()> {
    let mut task_list = load_tasks(path)?;

    loop {
        println!("\n========== rtodo タスク管理 ==========");
        let mut tasks = task_list.filter(false, false, None);
        sort_tasks(&mut tasks, SortBy::Id);
        if tasks.is_empty() {
            println!("（タスクはありません）");
        } else {
            for task in tasks {
                println!("  {task}");
            }
        }

        println!("--------------------------------------");
        println!("1:追加 2:完了 3:編集 4:削除 5:検索 0:終了");
        let choice = prompt("番号を入力 > ")?;

        match choice.as_str() {
            "1" => {
                let title = prompt("タイトル > ")?;
                if title.trim().is_empty() {
                    println!("タイトルが空のため追加できません");
                    continue;
                }
                let p_in = prompt("優先度 (h/m/l、空で m) > ")?;
                let priority = if p_in.is_empty() {
                    Priority::Medium
                } else if let Some(p) = parse_priority(&p_in) {
                    p
                } else {
                    println!("優先度は h / m / l のいずれかで入力してください");
                    continue;
                };
                let due_in = prompt("期限日（YYYY-MM-DD、空でなし) > ")?;
                let due = if due_in.is_empty() {
                    None
                } else if let Ok(date) = NaiveDate::parse_from_str(&due_in, "%Y-%m-%d") {
                    Some(date)
                } else {
                    println!("日付は 2026-12-31 の形式で入力してください");
                    continue;
                };
                let id = task_list.add_with_due(title, priority, due);
                save_tasks(path, &task_list)?;
                println!("タスクを追加しました(ID: {id})");
            }
            "2" => {
                let id_in = prompt("完了にする ID > ")?;
                if let Ok(id) = id_in.parse::<u32>() {
                    if task_list.complete(id) {
                        save_tasks(path, &task_list)?;
                        println!("タスク {id} を完了にしました");
                    } else {
                        println!("ID {id} のタスクが見つかりません");
                    }
                } else {
                    println!("数字で ID を入力してください");
                }
            }
            "3" => {
                let id_in = prompt("編集する ID > ")?;
                let Ok(id) = id_in.parse::<u32>() else {
                    println!("数字でIDを入力してください");
                    continue;
                };
                let title_in = prompt("新しいタイトル（変更しないなら空） > ")?;
                let new_title = if title_in.is_empty() {
                    None
                } else {
                    Some(title_in)
                };
                let p_in = prompt("新しい優先度(h/m/l、変更しないなら空) > ")?;
                let new_priority = if p_in.is_empty() {
                    None
                } else if let Some(p) = parse_priority(&p_in) {
                    Some(p)
                } else {
                    println!("優先度は h / m / l のいずれかで入力してください");
                    continue;
                };
                if new_title.is_none() && new_priority.is_none() {
                    println!("変更内容が入力されませんでした");
                    continue;
                }
                if task_list.edit(id, new_title, new_priority) {
                    save_tasks(path, &task_list)?;
                    println!("タスク {id} を更新しました");
                } else {
                    println!("ID {id} のタスクが見つかりません");
                }
            }
            "4" => {
                let id_in = prompt("削除する ID > ")?;
                if let Ok(id) = id_in.parse::<u32>() {
                    if task_list.delete(id) {
                        save_tasks(path, &task_list)?;
                        println!("タスク {id} を削除しました。");
                    } else {
                        println!("ID {id} のタスクが見つかりません");
                    }
                } else {
                    println!("数字でIDを入力してください");
                }
            }
            "5" => {
                let keyword = prompt("検索キーワード > ")?;
                let found = task_list.search(&keyword);
                if found.is_empty() {
                    println!("該当するタスクはありません");
                } else {
                    for task in found {
                        println!(" {task}");
                    }
                }
            }
            "0" | "q" => {
                println!("終了します。");
                break;
            }
            _ => println!("0~5 の番号を入力してください"),
        }
    }

    Ok(())
}
