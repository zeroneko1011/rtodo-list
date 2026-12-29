// storage モジュール: JSON ファイルの読み込み・保存を担当（Phase 3 で実装済み）

use crate::model::TaskList;
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// アプリ共通の Result 型エイリアス
pub type AppResult<T> = Result<T, Box<dyn Error>>;

/// 実行ファイル (rtodo.exe)と同じフォルダのtasks.jsonのパスを返す
pub fn default_data_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("tasks.json")))
        .unwrap_or_else(|| PathBuf::from("tasks.json"))
}

/// JSON ファイルから TaskList を読み込む
/// ファイルが存在しない場合は空の TaskList を返す
pub fn load_tasks(path: &Path) -> AppResult<TaskList> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(TaskList::new()),
        Err(e) => return Err(e.into()),
    };

    let task_list = serde_json::from_str(&content)?;
    Ok(task_list)
}

/// TaskList を整形 JSON としてファイルに保存する
pub fn save_tasks(path: &Path, task_list: &TaskList) -> AppResult<()> {
    let json = serde_json::to_string_pretty(task_list)?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Priority;

    #[test]
    fn test_load_missing_file_returns_empty() {
        let path = std::env::temp_dir().join("rtodo_test_not_found_12345.json");
        let _ = fs::remove_file(&path);

        let loaded = load_tasks(&path).expect("存在しないファイルは空リストで成功するべき");
        assert_eq!(loaded, TaskList::new());
    }

    #[test]
    fn test_save_and_load_roundtrip() {
        let path = std::env::temp_dir().join("rtodo_test_roundtrip.json");
        let _ = fs::remove_file(&path);

        let mut list = TaskList::new();
        let id1 = list.add(String::from("JSONに保存"), Priority::High);
        list.add(String::from("読み込み確認"), Priority::Low);
        list.complete(id1);

        save_tasks(&path, &list).expect("保存に成功するべき");
        let loaded = load_tasks(&path).expect("読み込みに成功するべき");

        assert_eq!(loaded, list);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_load_invalid_json_returns_err() {
        let path = std::env::temp_dir().join("rtodo_test_invalid.json");
        fs::write(&path, "{ invalid json").unwrap();

        let result = load_tasks(&path);
        assert!(result.is_err(), "壊れた JSON は Err を返すべき");

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_load_old_json_without_due() {
        let path = std::env::temp_dir().join("rtodo_test_old_format.json");
        let old_json = r#"{
        "tasks": [
            { "id": 1, "title": "古いタスク", "done": false, "priority": "High" }
        ],
        "next_id": 2
    }"#;
        fs::write(&path, old_json).unwrap();

        let loaded = load_tasks(&path).expect("due がない古いJSONも読み込めるべき");
        assert_eq!(loaded.list().len(), 1);
        assert_eq!(loaded.list()[0].due, None);

        let _ = fs::remove_file(&path);
    }
}
