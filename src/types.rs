use chrono::NaiveDate;
use ratatui::layout::Rect;
use rusqlite::Connection;
use std::{error::Error, ops::Range, path::PathBuf, sync::mpsc::Receiver};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub project_id: Option<i64>,
    pub parent_id: Option<i64>,
    /// `None` for top-level tasks.
    pub parent_title: Option<String>,
    pub subtask_count: usize,
    pub due_date: Option<NaiveDate>,
    /// 1 (highest) to 3; `None` when unset.
    pub priority: Option<u8>,
    /// UTC completion time; `None` for pending tasks and tasks completed before it was recorded.
    pub completed_at: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Project {
    pub id: i64,
    pub name: String,
    /// One line, at most `MAX_PROJECT_DESCRIPTION` characters; empty when unset.
    pub description: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Today,
    All,
    Pending,
    Completed,
    /// Unfinished tasks and subtasks with this priority (1 to 3).
    Priority(u8),
}

/// Order of pending tasks in the main list; completed tasks always follow, newest first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Manual,
    /// Oldest created first.
    CreatedAsc,
    /// Newest created first.
    CreatedDesc,
    /// P1 first, unset last; ties keep the manual order.
    Priority,
    /// Soonest due first, undated last; ties keep the manual order.
    DueDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Add,
    Edit,
    ToggleCompletion,
    Delete,
    Move,
    Duplicate,
    /// Opens the priority popup for the hovered task.
    Priority,
    ClearPriority,
    ClearDueDate,
    /// Opens the project filter popup.
    Filter,
    ShowFilter(usize),
    /// Opens Inbox with the given filter and focuses its navigation section.
    GoToInboxFilter(usize),
    OpenProject(i64),
    OpenTask(i64),
    ResetHistory,
    Quit,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum TaskField {
    #[default]
    Title,
    Description,
    DueDate,
}

#[derive(Clone)]
pub struct DatePhrase {
    pub range: Range<usize>,
    pub date: NaiveDate,
}

#[derive(Clone)]
pub struct AutoDate {
    pub previous_due_date: String,
    pub field: TaskField,
    pub phrase: DatePhrase,
}

#[derive(Clone, Default)]
pub struct TaskDraft {
    pub cursors: Box<[crate::editor::TextCursor; 3]>,
    pub title: String,
    pub description: String,
    pub due_date: String,
    /// Not edited in the popup; carried so saves and duplicates keep it.
    pub priority: Option<u8>,
    pub auto_date: Option<AutoDate>,
    pub ignored_dates: Vec<(TaskField, String)>,
    pub focus: TaskField,
    pub subtasks: Vec<SubtaskDraft>,
    pub depth: usize,
}

#[derive(Clone)]
pub struct SubtaskDraft {
    pub id: Option<i64>,
    pub done: bool,
    pub draft: TaskDraft,
}

pub enum Mode {
    Browse,
    Help {
        scroll: u16,
    },
    Edit(Option<i64>, TaskDraft),
    Delete(i64),
    /// Confirms deleting the given number of tasks listed in Inbox's Completed filter.
    DeleteCompleted(usize),
    Nuke {
        tasks: usize,
        projects: usize,
        commits: usize,
    },
    ResetHistory {
        commits: usize,
    },
    Palette {
        query: String,
        selected: usize,
    },
    ProjectEdit(Option<i64>, String),
    ProjectDescription(i64, String),
    ProjectDelete(i64),
    CommitEdit(String),
    NoChanges,
    RemoteEdit(String),
    Move {
        task: i64,
        selected: usize,
    },
    Filter {
        selected: usize,
    },
    Sort {
        selected: usize,
    },
    Priority {
        task: i64,
        selected: usize,
    },
}

pub struct Commit {
    pub hash: String,
    pub subject: String,
}

pub struct PullPlan {
    pub(crate) previous_head: Option<String>,
    pub(crate) hash: String,
    pub(crate) branch: String,
    pub(crate) snapshot: Vec<u8>,
}

pub enum SyncResult {
    Message(String),
    Pull(PullPlan),
}

#[derive(Clone)]
pub struct History {
    pub directory: PathBuf,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum TaskPane {
    #[default]
    Details,
    Subtasks,
}

pub struct TaskView {
    pub focus: TaskPane,
    pub task: Task,
    pub parent_title: Option<String>,
    pub children: Vec<Task>,
    pub selected_child: usize,
    pub scroll: u16,
}

pub struct App {
    pub(crate) db: Connection,
    pub(crate) palette_tasks: Vec<Task>,
    pub tasks: Vec<Task>,
    pub projects: Vec<Project>,
    pub selected_project: usize,
    pub current_project: Option<i64>,
    pub projects_focused: bool,
    pub commits_focused: bool,
    pub uncommitted_changes: bool,
    pub remote_url: String,
    pub(crate) sync_receiver: Option<Receiver<std::result::Result<SyncResult, String>>>,
    pub(crate) history: Option<History>,
    pub commits: Vec<Commit>,
    pub selected_commit: usize,
    pub commit_details: String,
    pub detail_scroll: u16,
    pub(crate) help_page_size: u16,
    pub selected_task: usize,
    pub task_view: Option<TaskView>,
    pub(crate) task_path: Vec<i64>,
    pub(crate) new_task_parent: Option<i64>,
    pub(crate) viewport: Rect,
    pub(crate) input_cursor: crate::editor::TextCursor,
    pub navigation_focused: bool,
    pub selected_filter: usize,
    /// Saved sort of the shown project or Inbox filter, reloaded with the list.
    pub sort: Sort,
    /// Inbox filter and selected row, saved while a project list is shown.
    pub(crate) inbox_state: Option<(usize, usize)>,
    pub mode: Mode,
    /// Set by Shift+E once the hovered task's popup is open; the event loop launches the editor.
    pub(crate) external_edit_requested: bool,
    /// Set by Shift+C with the hovered task's text; the event loop sends it to the clipboard.
    pub(crate) clipboard_request: Option<String>,
    pub message: String,
}
