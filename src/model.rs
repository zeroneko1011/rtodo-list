// model モジュール: タスクのデータ構造（Priority / Task / TaskList）と操作ロジックを担当

use chrono::NaiveDate;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fmt;

/// タスクの優先度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "LOW"),
            Priority::Medium => write!(f, "MED"),
            Priority::High => write!(f, "HIGH"),
        }
    }
}

/// タスク一覧の並び順
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortBy {
    Id,
    Priority,
}

/// 1件のタスク
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub priority: Priority,
    #[serde(default)]
    pub due: Option<NaiveDate>,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.done { "x" } else { " " };
        match self.due {
            Some(due) => write!(
                f,
                "[{mark}] #{}: {} [{}] (期限: {due})",
                self.id, self.title, self.priority
            ),
            None => write!(
                f,
                "[{mark}] #{}: {} [{}]",
                self.id, self.title, self.priority
            ),
        }
    }
}

/// タスク一覧と採番を管理する構造体
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskList {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    #[cfg(test)]
    pub fn add(&mut self, title: String, priority: Priority) -> u32 {
        self.add_with_due(title, priority, None)
    }

    pub fn add_with_due(
        &mut self,
        title: String,
        priority: Priority,
        due: Option<NaiveDate>,
    ) -> u32 {
        let id = self.next_id;
        self.next_id += 1;

        self.tasks.push(Task {
            id,
            title,
            done: false,
            priority,
            due,
        });

        id
    }

    #[cfg(test)]
    pub fn list(&self) -> &[Task] {
        &self.tasks
    }

    pub fn complete(&mut self, id: u32) -> bool {
        for task in &mut self.tasks {
            if task.id == id {
                task.done = true;
                return true;
            }
        }
        false
    }

    //指定したIDのタスクのタイトルや優先度を変更する。
    pub fn edit(
        &mut self,
        id: u32,
        new_title: Option<String>,
        new_priority: Option<Priority>,
    ) -> bool {
        for task in &mut self.tasks {
            if task.id == id {
                if let Some(title) = new_title {
                    task.title = title;
                }
                if let Some(priority) = new_priority {
                    task.priority = priority;
                }
                return true;
            }
        }
        false
    }

    pub fn delete(&mut self, id: u32) -> bool {
        if let Some(index) = self.tasks.iter().position(|t| t.id == id) {
            self.tasks.remove(index);
            true
        } else {
            false
        }
    }

    /// 条件に一致するタスクの参照一覧をイテレータで絞り込んで返す
    pub fn filter(
        &self,
        pending_only: bool,
        done_only: bool,
        priority: Option<Priority>,
    ) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|task| {
                if pending_only && task.done {
                    return false;
                }
                if done_only && !task.done {
                    return false;
                }
                if let Some(p) = priority
                    && task.priority != p
                {
                    return false;
                }
                true
            })
            .collect()
    }

    /// タイトルにキーワードを含むタスクを大文字・小文字を区別せず検索する
    pub fn search(&self, keyword: &str) -> Vec<&Task> {
        let keyword_lower = keyword.to_lowercase();
        self.tasks
            .iter()
            .filter(|task| task.title.to_lowercase().contains(&keyword_lower))
            .collect()
    }
}

/// タスク一覧を指定した基準で並び替える
pub fn sort_tasks(tasks: &mut [&Task], sort_by: SortBy) {
    match sort_by {
        SortBy::Id => {
            tasks.sort_by_key(|task| task.id);
        }
        SortBy::Priority => {
            // 優先度が高い順（High -> Medium -> Low）、同じ優先度なら ID の小さい順
            tasks.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_list() {
        let mut list = TaskList::new();
        assert_eq!(list.list().len(), 0);

        let id1 = list.add(String::from("タスク1"), Priority::High);
        let id2 = list.add(String::from("タスク2"), Priority::Low);

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(list.list().len(), 2);
        assert_eq!(list.list()[0].title, "タスク1");
        assert!(!list.list()[0].done);
        assert_eq!(list.list()[0].priority, Priority::High);
    }

    #[test]
    fn test_complete_task() {
        let mut list = TaskList::new();
        let id = list.add(String::from("完了テスト"), Priority::Medium);

        assert!(list.complete(id));
        assert!(list.list()[0].done);
        assert!(!list.complete(999));
    }

    #[test]
    fn test_delete_task() {
        let mut list = TaskList::new();
        let id1 = list.add(String::from("残すタスク"), Priority::Low);
        let id2 = list.add(String::from("消すタスク"), Priority::High);

        assert!(list.delete(id2));
        assert_eq!(list.list().len(), 1);
        assert_eq!(list.list()[0].id, id1);
        assert!(!list.delete(id2));
    }

    // --- Phase 4 のテスト ---

    #[test]
    fn test_display_task() {
        let task = Task {
            id: 1,
            title: String::from("Displayを実装する"),
            done: false,
            priority: Priority::High,
            due: NaiveDate::from_ymd_opt(2026, 12, 31),
        };
        let text = task.to_string();
        assert!(text.contains("[ ]"));
        assert!(text.contains("1"));
        assert!(text.contains("Displayを実装する"));
        assert!(text.contains("HIGH"));
        assert!(text.contains("2026-12-31"));

        let done_task = Task {
            id: 2,
            title: String::from("完了済み"),
            done: true,
            priority: Priority::Low,
            due: None,
        };
        let done_text = done_task.to_string();
        assert!(done_text.contains("[x]"));
        assert!(done_text.contains("LOW"));
    }

    #[test]
    fn test_filter_tasks() {
        let mut list = TaskList::new();
        let id1 = list.add(String::from("重要・完了"), Priority::High);
        list.add(String::from("重要・未完了"), Priority::High);
        list.add(String::from("普通・未完了"), Priority::Medium);
        list.complete(id1);

        let pending = list.filter(true, false, None);
        assert_eq!(pending.len(), 2);

        let done = list.filter(false, true, None);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].id, id1);

        let high_pending = list.filter(true, false, Some(Priority::High));
        assert_eq!(high_pending.len(), 1);
        assert_eq!(high_pending[0].title, "重要・未完了");
    }

    #[test]
    fn test_search_tasks() {
        let mut list = TaskList::new();
        list.add(String::from("Rustのイテレータを学ぶ"), Priority::High);
        list.add(String::from("rustのトレイトを学ぶ"), Priority::Medium);
        list.add(String::from("買い物に行く"), Priority::Low);

        let results = list.search("RUST");
        assert_eq!(results.len(), 2);

        let none = list.search("Python");
        assert!(none.is_empty());
    }

    #[test]
    fn test_ids_do_not_reuse_after_delete() {
        let mut list = TaskList::new();
        let id1 = list.add(String::from("1つ目"), Priority::Low);
        let id2 = list.add(String::from("2つ目"), Priority::Medium);

        assert!(list.delete(id2));
        let id3 = list.add(String::from("3つ目"), Priority::High);

        assert_eq!(id1, 1);
        assert_eq!(id3, 3);
    }

    #[test]
    fn test_sort_tasks() {
        let mut list = TaskList::new();
        list.add(String::from("低いタスク"), Priority::Low);
        list.add(String::from("高いタスク"), Priority::High);
        list.add(String::from("普通タスク"), Priority::Medium);

        let mut tasks = list.filter(false, false, None);
        sort_tasks(&mut tasks, SortBy::Priority);

        assert_eq!(tasks[0].priority, Priority::High);
        assert_eq!(tasks[1].priority, Priority::Medium);
        assert_eq!(tasks[2].priority, Priority::Low);
    }

    #[test]
    fn test_edit_task() {
        let mut list = TaskList::new();
        let id = list.add(String::from("元のタイトル"), Priority::Low);

        //タイトルだけ変更
        assert!(list.edit(id, Some(String::from("新しいタイトル")), None));
        assert_eq!(list.list()[0].title, "新しいタイトル");
        assert_eq!(list.list()[0].priority, Priority::Low);

        //優先度だけ変更
        assert!(list.edit(id, None, Some(Priority::High)));
        assert_eq!(list.list()[0].priority, Priority::High);

        //存在しないIDはfalse
        assert!(!list.edit(999, Some(String::from("なし")), None));
    }
}
