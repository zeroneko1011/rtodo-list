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
