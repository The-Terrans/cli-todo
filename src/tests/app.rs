use super::*;
use crate::types::SubtaskDraft;
use std::path::Path;

#[test]
fn task_views_drill_down_add_children_edit_and_complete_without_popups() -> Result<()> {
    let mut app = app()?;
    let grandchild = SubtaskDraft {
        id: None,
        done: false,
        draft: TaskDraft {
            title: "grandchild".into(),
            ..TaskDraft::default()
        },
    };
    let child = SubtaskDraft {
        id: None,
        done: false,
        draft: TaskDraft {
            title: "child".into(),
            subtasks: vec![grandchild],
            ..TaskDraft::default()
        },
    };
    db::save_task_tree(
        &app.db,
        None,
        &TaskDraft {
            title: "parent".into(),
            description: "details\n".repeat(20),
            due_date: "2000-01-01".into(),
            subtasks: vec![child],
            ..TaskDraft::default()
        },
        None,
    )?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "parent");
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Details);
    app.handle_key(KeyCode::Enter)?;
    assert!(
        matches!(&app.mode, Mode::Edit(Some(id), draft) if *id == app.task_view.as_ref().unwrap().task.id && draft.title == "parent" && draft.due_date == "2000-01-01")
    );
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Details);
    app.handle_key(KeyCode::Down)?;
    assert!(app.task_view.as_ref().unwrap().scroll > 0);
    for key in [KeyCode::Tab, KeyCode::BackTab] {
        let scroll = app.task_view.as_ref().unwrap().scroll;
        app.handle_key(key)?;
        assert!(app.navigation_focused);
        app.handle_key(key)?;
        assert!(!app.navigation_focused);
        let view = app.task_view.as_ref().unwrap();
        assert_eq!(view.focus, TaskPane::Details);
        assert_eq!(view.scroll, scroll);
        assert_eq!(view.task.title, "parent");
        assert!(matches!(app.mode, Mode::Browse));
    }
    app.handle_key(KeyCode::Right)?;
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Subtasks);
    for key in [KeyCode::Tab, KeyCode::BackTab] {
        app.handle_key(key)?;
        assert!(app.navigation_focused);
        app.handle_key(key)?;
        assert!(!app.navigation_focused);
        assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Subtasks);
        assert!(matches!(app.mode, Mode::Browse));
    }
    app.handle_key(KeyCode::Left)?;
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Details);
    app.handle_key(KeyCode::Left)?;
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Subtasks);
    app.handle_key(KeyCode::Right)?;
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Details);
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "child");
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Details);
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.task_view.as_ref().unwrap().children.is_empty());
    app.handle_key(KeyCode::Left)?;
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::BackTab)?;
    assert_eq!(app.task_view.as_ref().unwrap().focus, TaskPane::Details);
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "grandchild"));
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "grandchild");
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "child");
    app.handle_key(KeyCode::Esc)?;
    let parent = app.task_view.as_ref().unwrap().task.id;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "parent");
    app.handle_key(KeyCode::Char('a'))?;
    assert_eq!(app.new_task_parent, Some(parent));
    for c in "added".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.task_view.as_ref().unwrap().children.len(), 2);
    assert_eq!(app.tasks.len(), 1);
    assert_eq!(
        db::list_tasks(&app.db, Filter::All)?
            .last()
            .unwrap()
            .parent_id,
        Some(parent)
    );
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.new_task_parent, None);
    assert_eq!(app.task_view.as_ref().unwrap().children.len(), 2);
    app.handle_key(KeyCode::Char('r'))?;
    assert!(
        matches!(app.mode, Mode::Sort { .. }),
        "r sorts instead of editing"
    );
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Left)?;
    app.handle_key(KeyCode::Char('e'))?;
    assert!(matches!(app.mode, Mode::Edit(Some(id), _) if id == parent));
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "parent!");
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Char('x'))?;
    assert!(app.task_view.as_ref().unwrap().task.done);
    app.handle_key(KeyCode::Char('x'))?;
    assert!(!app.task_view.as_ref().unwrap().task.done);
    assert!(app
        .task_view
        .as_ref()
        .unwrap()
        .children
        .iter()
        .all(|task| task.done));
    app.handle_key(KeyCode::Char('x'))?;
    assert!(db::list_tasks(&app.db, Filter::All)?
        .iter()
        .all(|task| task.done));
    app.handle_key(KeyCode::Char(' '))?;
    assert!(app.task_view.as_ref().unwrap().task.done);
    // The reopened child moves above its completed sibling.
    let reopened = &app.task_view.as_ref().unwrap().children[0];
    assert!(reopened.title == "added" && !reopened.done);
    app.handle_key(KeyCode::Char('x'))?;
    assert!(!app.task_view.as_ref().unwrap().task.done);
    assert!(!app.task_view.as_ref().unwrap().children[0].done);
    app.handle_key(KeyCode::Char('x'))?;
    assert!(db::list_tasks(&app.db, Filter::All)?
        .iter()
        .all(|task| task.done));
    app.handle_key(KeyCode::Esc)?;
    assert!(app.task_view.is_none());
    assert!(!app.navigation_focused);
    app.handle_key(KeyCode::Esc)?;
    assert!(app.navigation_focused);
    Ok(())
}

#[test]
fn date_phrases_override_due_dates_and_are_removed_on_create_reword_and_subtasks() -> Result<()> {
    let mut app = app()?;
    let today = chrono::Local::now().date_naive();
    app.mode = Mode::Edit(
        None,
        TaskDraft {
            title: "do chores next week".into(),
            due_date: "2030-01-01".into(),
            ..TaskDraft::default()
        },
    );
    if let Mode::Edit(_, draft) = &mut app.mode {
        App::update_auto_date(draft);
    }
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "do chores");
    assert_eq!(
        app.tasks[0].due_date,
        today.checked_add_days(chrono::Days::new(7))
    );
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('e'))?;
    if let Mode::Edit(_, draft) = &mut app.mode {
        draft.description = "finish 12 oct 2026".into();
        App::update_auto_date(draft);
    }
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].description, "finish");
    assert_eq!(app.tasks[0].due_date, parse_due_date("2026-10-12")?);
    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "child in 3 days")?;
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(view.children[0].title, "child");
    assert_eq!(
        view.children[0].due_date,
        today.checked_add_days(chrono::Days::new(3))
    );
    assert_eq!(view.children[0].parent_id, Some(view.task.id));
    app.handle_key(KeyCode::Char('a'))?;
    if let Mode::Edit(_, draft) = &mut app.mode {
        draft.title = "tomorrow".into();
        draft.due_date = "2030-01-01".into();
        App::update_auto_date(draft);
    }
    app.handle_key(KeyCode::Enter)?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "tomorrow" && draft.auto_date.is_some())
    );
    assert_eq!(
        app.message,
        "Title cannot be empty after removing the date phrase"
    );
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 2);
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Esc)?;
    Ok(())
}

#[test]
fn live_dates_can_be_dismissed_without_cancelling_and_backspace_only_clears_keywords() -> Result<()>
{
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    if let Mode::Edit(_, draft) = &mut app.mode {
        draft.due_date = "2030-01-01".into();
    }
    for c in "chore today".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_some() && !draft.due_date.is_empty())
    );
    app.handle_key(KeyCode::Esc)?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_none() && draft.due_date.is_empty() && draft.title == "chore today")
    );
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "chore today");
    assert_eq!(app.tasks[0].due_date, None);
    app.handle_key(KeyCode::Char('a'))?;
    for c in "chore today note".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key(KeyCode::Backspace)?;
    assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_some()));
    for _ in 0..4 {
        app.handle_key(KeyCode::Backspace)?;
    }
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "chore today" && draft.auto_date.is_some())
    );
    app.handle_key(KeyCode::Backspace)?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "chore toda" && draft.auto_date.is_none() && draft.due_date.is_empty())
    );
    app.handle_key(KeyCode::Char('y'))?;
    assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_some()));
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('!'))?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_none() && draft.due_date.is_empty())
    );
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[1].title, "chore today!");
    assert_eq!(app.tasks[1].due_date, None);
    Ok(())
}

#[test]
fn backspace_does_not_recreate_alias_dates_and_partial_words_keep_manual_dates() -> Result<()> {
    let mut app = app()?;
    app.mode = Mode::Edit(
        None,
        TaskDraft {
            due_date: "2030-01-01".into(),
            ..TaskDraft::default()
        },
    );
    for c in "tomatoes".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_none() && draft.due_date == "2030-01-01")
    );
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('a'))?;
    for c in "work tomorrow".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    for _ in 0..5 {
        app.handle_key(KeyCode::Backspace)?;
        assert!(
            matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_none() && draft.due_date.is_empty())
        );
    }
    app.handle_key(KeyCode::Char('!'))?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "work tom!" && draft.auto_date.is_none())
    );
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "work tom!");
    assert_eq!(app.tasks[0].due_date, None);
    Ok(())
}

#[test]
fn manual_date_edits_dismiss_highlights_and_keep_keyword_text() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    for c in "work today".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key(KeyCode::BackTab)?;
    for _ in 0..10 {
        app.handle_key(KeyCode::Backspace)?;
    }
    for c in "2031-01-01".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.auto_date.is_none()));
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "work today");
    assert_eq!(app.tasks[0].due_date, parse_due_date("2031-01-01")?);
    Ok(())
}

#[test]
fn next_month_and_day_first_dates_fill_live_from_title_and_description() -> Result<()> {
    let mut app = app()?;
    let expected = chrono::Local::now()
        .date_naive()
        .checked_add_months(chrono::Months::new(1))
        .unwrap()
        .to_string();
    app.handle_key(KeyCode::Char('a'))?;
    for c in "work next month".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.due_date == expected && draft.auto_date.is_some())
    );
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "work");
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Tab)?;
    for c in "finish 12-12-2000".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.due_date == "2000-12-12" && draft.auto_date.as_ref().unwrap().field == TaskField::Description)
    );
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))?;
    assert_eq!(app.tasks[0].description, "finish");
    assert_eq!(app.tasks[0].due_date, parse_due_date("2000-12-12")?);
    Ok(())
}

#[test]
fn task_popups_cycle_only_title_description_and_due_date() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    for reword in [false, true] {
        if reword {
            app.handle_key(KeyCode::Char('t'))?;
            app.handle_key(KeyCode::Enter)?;
            app.handle_key(KeyCode::Char('0'))?;
            app.handle_key(KeyCode::Char('e'))?;
        }
        for field in [TaskField::Description, TaskField::DueDate, TaskField::Title] {
            app.handle_key(KeyCode::Tab)?;
            assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.focus == field));
        }
        for field in [TaskField::DueDate, TaskField::Description, TaskField::Title] {
            app.handle_key(KeyCode::BackTab)?;
            assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.focus == field));
        }
    }
    Ok(())
}

#[test]
fn x_toggles_selected_tasks_in_the_main_list() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('t'))?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('x'))?;
    assert!(app.tasks[0].done);
    app.handle_key(KeyCode::Char('x'))?;
    assert!(!app.tasks[0].done);
    assert!(app.task_view.is_none());
    Ok(())
}

#[test]
fn shift_e_requests_external_edit_only_for_a_hovered_task() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('E'))?;
    assert!(matches!(app.mode, Mode::Browse) && !app.external_edit_requested);
    keys(
        &mut app,
        &[KeyCode::Char('a'), KeyCode::Char('t'), KeyCode::Enter],
    )?;
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('E'))?;
    assert!(matches!(app.mode, Mode::Browse) && !app.external_edit_requested);
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('E'), KeyModifiers::SHIFT))?;
    let id = app.tasks[0].id;
    assert!(matches!(&app.mode, Mode::Edit(Some(edited), _) if *edited == id));
    assert!(app.external_edit_requested);
    app.external_edit_requested = false;
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('E'))?;
    assert!(matches!(&app.mode, Mode::Edit(Some(edited), _) if *edited == id));
    assert!(app.external_edit_requested);
    Ok(())
}

#[test]
fn shift_c_copies_the_hovered_task_title_and_description() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('C'))?;
    assert_eq!(app.clipboard_request, None);
    db::save_task_tree(
        &app.db,
        None,
        &TaskDraft {
            title: "parent".into(),
            description: "details".into(),
            subtasks: vec![SubtaskDraft {
                id: None,
                done: false,
                draft: TaskDraft {
                    title: "child".into(),
                    ..TaskDraft::default()
                },
            }],
            ..TaskDraft::default()
        },
        None,
    )?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('C'))?;
    assert_eq!(app.clipboard_request, None);
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('C'), KeyModifiers::SHIFT))?;
    assert_eq!(
        app.clipboard_request.take().as_deref(),
        Some("parent\n\ndetails")
    );
    assert_eq!(app.message, "Copied task to clipboard");
    // An opened task copies itself from Details and the highlighted child from Subtasks.
    keys(&mut app, &[KeyCode::Enter, KeyCode::Char('C')])?;
    assert_eq!(
        app.clipboard_request.take().as_deref(),
        Some("parent\n\ndetails")
    );
    keys(&mut app, &[KeyCode::Right, KeyCode::Char('C')])?;
    assert_eq!(app.clipboard_request.as_deref(), Some("child"));
    Ok(())
}

#[test]
fn task_details_scroll_clamps_and_delete_returns_to_parent() -> Result<()> {
    let mut app = app()?;
    db::save_task_tree(
        &app.db,
        None,
        &TaskDraft {
            title: "long".into(),
            description: "line\n".repeat(100),
            ..TaskDraft::default()
        },
        None,
    )?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::End)?;
    assert!(app.task_view.as_ref().unwrap().scroll > 0);
    app.resize(50);
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(
        view.scroll,
        crate::ui::task_detail_scroll_bounds(view, app.viewport).0
    );
    app.handle_key(KeyCode::Home)?;
    assert_eq!(app.task_view.as_ref().unwrap().scroll, 0);
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('c'))?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "c");
    app.handle_key(KeyCode::Char('d'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "long");
    assert!(app.task_view.as_ref().unwrap().children.is_empty());
    app.handle_key(KeyCode::Char('1'))?;
    assert!(app.task_view.is_none());
    assert!(app.task_path.is_empty());
    Ok(())
}

#[test]
fn deleting_highlighted_subtasks_preserves_parent_siblings_and_focus() -> Result<()> {
    let mut app = app()?;
    create_task(&mut app, "parent")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "keep")?;
    create_task(&mut app, "delete")?;
    let parent = app.task_view.as_ref().unwrap().task.id;
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Enter)?;
    let child = app.task_view.as_ref().unwrap().task.id;
    create_task(&mut app, "grandchild")?;
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('d'))?;
    assert!(matches!(app.mode, Mode::Delete(id) if id == child));
    for key in ['y', 'n', 'q'] {
        app.handle_key(KeyCode::Char(key))?;
    }
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 4);
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 4);
    app.handle_key(KeyCode::Char('d'))?;
    app.handle_key(KeyCode::Enter)?;
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(view.task.id, parent);
    assert_eq!(view.focus, TaskPane::Subtasks);
    assert_eq!(view.selected_child, 0);
    assert_eq!(view.children.len(), 1);
    assert_eq!(view.children[0].title, "keep");
    assert_eq!(view.task.subtask_count, 1);
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 2);
    let sibling = view.children[0].id;
    app.task_view.as_mut().unwrap().selected_child = usize::MAX;
    app.execute_action(Action::Delete)?;
    assert!(
        matches!(app.mode, Mode::Browse),
        "invalid child selection must not delete its parent"
    );
    app.task_view.as_mut().unwrap().selected_child = 0;
    app.execute_action(Action::Delete)?;
    assert!(matches!(app.mode, Mode::Delete(id) if id == sibling));
    app.handle_key(KeyCode::Enter)?;
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(view.task.id, parent);
    assert_eq!(view.focus, TaskPane::Details);
    assert!(view.children.is_empty());
    assert_eq!(view.task.subtask_count, 0);
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    app.handle_key(KeyCode::Char('d'))?;
    assert!(matches!(app.mode, Mode::Delete(id) if id == parent));
    app.handle_key(KeyCode::Esc)?;
    Ok(())
}

#[test]
fn e_edits_the_highlighted_subtask_and_returns_to_the_parent() -> Result<()> {
    let mut app = app()?;
    create_task(&mut app, "parent")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "first")?;
    create_task(&mut app, "second")?;
    let parent = app.task_view.as_ref().unwrap().task.id;
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Down)?;
    let second = app.task_view.as_ref().unwrap().children[1].id;
    app.handle_key(KeyCode::Char('e'))?;
    assert!(
        matches!(&app.mode, Mode::Edit(Some(id), draft) if *id == second && draft.title == "second")
    );
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Enter)?;
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(view.task.id, parent);
    assert_eq!(view.focus, TaskPane::Subtasks);
    assert_eq!(view.children[1].title, "second!");
    app.handle_key(KeyCode::Left)?;
    app.handle_key(KeyCode::Char('e'))?;
    assert!(matches!(app.mode, Mode::Edit(Some(id), _) if id == parent));
    Ok(())
}

#[test]
fn due_dates_validate_preserve_drafts_and_can_be_cleared() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    for c in "dated task".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key(KeyCode::Tab)?;
    for c in "notes".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key(KeyCode::Tab)?;
    for c in "2026-02-30".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert!(app.message.contains("YYYY-MM-DD"));
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.focus == TaskField::DueDate && draft.title == "dated task" && draft.description == "notes")
    );
    assert!(db::list_tasks(&app.db, Filter::All)?.is_empty());
    for _ in 0..10 {
        app.handle_key(KeyCode::Backspace)?;
    }
    for c in "2028-02-29".chars() {
        app.handle_key(KeyCode::Char(c))?;
    }
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))?;
    assert_eq!(app.tasks[0].due_date, parse_due_date("2028-02-29")?);
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Backspace)?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.tasks[0].due_date, parse_due_date("2028-02-29")?);
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Tab)?;
    for _ in 0..10 {
        app.handle_key(KeyCode::Backspace)?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].due_date, None);
    Ok(())
}

fn create_task(app: &mut App, title: &str) -> Result<()> {
    app.handle_key(KeyCode::Char('a'))?;
    for character in title.chars() {
        app.handle_key(KeyCode::Char(character))?;
    }
    app.handle_key(KeyCode::Enter)?;
    Ok(())
}

#[test]
fn nested_tasks_are_created_reworded_and_deleted_from_the_right_panel() -> Result<()> {
    let mut app = app()?;
    create_task(&mut app, "parent")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "child")?;
    app.handle_key(KeyCode::Right)?;
    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "grandchild")?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('q'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "child");
    app.handle_key(KeyCode::Char('x'))?;
    assert!(db::list_tasks(&app.db, Filter::All)?[2].done);
    app.handle_key(KeyCode::Char('x'))?;
    assert!(!app.task_view.as_ref().unwrap().task.done);
    assert!(db::list_tasks(&app.db, Filter::All)?[2].done);
    app.handle_key(KeyCode::Char('d'))?;
    for key in ['y', 'n', 'q'] {
        assert!(!app.handle_key(KeyCode::Char(key))?);
    }
    assert!(matches!(app.mode, Mode::Delete(_)));
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
    app.handle_key(KeyCode::Char('d'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "parent");
    Ok(())
}

#[test]
fn palette_opens_subtasks_for_rewording_and_nesting_is_bounded() -> Result<()> {
    let mut app = app()?;
    create_task(&mut app, "p")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "child")?;
    app.toggle_palette()?;
    for character in "child".chars() {
        app.handle_key(KeyCode::Char(character))?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.task_view.as_ref().unwrap().task.title, "child");
    app.handle_key(KeyCode::Char('e'))?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "child" && draft.depth == 1)
    );
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?[1].title, "child!");
    assert_eq!(
        db::list_tasks(&app.db, Filter::All)?[1].parent_id,
        Some(app.tasks[0].id)
    );
    let mut draft = TaskDraft {
        title: "leaf".into(),
        ..TaskDraft::default()
    };
    for _ in 0..MAX_SUBTASK_DEPTH {
        draft = TaskDraft {
            title: "ancestor".into(),
            subtasks: vec![SubtaskDraft {
                id: None,
                done: false,
                draft,
            }],
            ..TaskDraft::default()
        };
    }
    db::save_task_tree(&app.db, None, &draft, None)?;
    let leaf = db::list_tasks(&app.db, Filter::All)?.last().unwrap().id;
    app.open_task(leaf, false)?;
    app.handle_key(KeyCode::Char('a'))?;
    assert!(app.message.contains("nesting limit"));
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.new_task_parent, None);
    assert!(app.task_view.as_ref().unwrap().children.is_empty());
    Ok(())
}

fn app() -> Result<App> {
    App::new_showing_all(db::open(Path::new(":memory:"))?)
}

pub(super) fn keys(app: &mut App, keys: &[KeyCode]) -> Result<()> {
    for key in keys {
        app.handle_key(*key)?;
    }
    Ok(())
}

fn search_actions(app: &mut App, query: &str) -> Result<()> {
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL))?;
    assert!(matches!(app.mode, Mode::Palette { .. }));
    for character in query.chars() {
        assert!(!app.handle_key_event(KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE))?);
    }
    Ok(())
}

#[test]
fn keybindings_help_scrolls_closes_and_preserves_focus_and_text_entry() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    db::create_task(&app.db, "project task", Some(app.db.last_insert_rowid()))?;
    app.refresh_projects()?;
    app.resize(10);
    for section in ['1', '2', '0', '3'] {
        app.handle_key(KeyCode::Char(section))?;
        let focus = (
            app.navigation_focused,
            app.projects_focused,
            app.commits_focused,
            app.current_project,
            app.selected_task,
            app.selected_project,
            app.selected_filter,
        );
        app.handle_key_event(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::SHIFT))?;
        assert!(matches!(app.mode, Mode::Help { scroll: 0 }));
        app.handle_key(KeyCode::Down)?;
        app.handle_key(KeyCode::PageDown)?;
        assert!(matches!(app.mode, Mode::Help { scroll: 7 }));
        app.handle_key(KeyCode::PageUp)?;
        app.handle_key(KeyCode::Up)?;
        app.handle_key(KeyCode::Up)?;
        assert!(matches!(app.mode, Mode::Help { scroll: 0 }));
        app.handle_key(KeyCode::End)?;
        app.handle_key(KeyCode::Down)?;
        assert!(
            matches!(app.mode, Mode::Help { scroll } if scroll == (KEYBINDINGS.len() - 6) as u16)
        );
        app.handle_key(KeyCode::Home)?;
        for ignored in ['q', 'D', 'r', 'p', '1'] {
            assert!(!app.handle_key(KeyCode::Char(ignored))?);
            assert!(matches!(app.mode, Mode::Help { .. }));
        }
        app.handle_key(KeyCode::Char('?'))?;
        assert!(matches!(app.mode, Mode::Browse));
        assert_eq!(
            focus,
            (
                app.navigation_focused,
                app.projects_focused,
                app.commits_focused,
                app.current_project,
                app.selected_task,
                app.selected_project,
                app.selected_filter
            )
        );
    }
    app.handle_key(KeyCode::Char('?'))?;
    app.handle_key(KeyCode::End)?;
    app.resize(100);
    assert!(matches!(app.mode, Mode::Help { scroll: 0 }));
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('2'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('?'))?;
    assert!(matches!(&app.mode, Mode::ProjectEdit(None, text) if text == "?"));
    app.handle_key(KeyCode::Esc)?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL))?;
    app.handle_key(KeyCode::Char('?'))?;
    assert!(matches!(&app.mode, Mode::Palette { query, .. } if query == "?"));
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    assert_eq!(db::list_projects(&app.db)?.len(), 1);
    Ok(())
}

#[test]
fn nuke_requires_confirmation_and_keeps_failed_deletions_atomic() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    let work = app.db.last_insert_rowid();
    db::create_task(&app.db, "completed project task", Some(work))?;
    db::toggle_task(&app.db, app.db.last_insert_rowid())?;
    db::save_project(&app.db, None, "Home")?;
    db::create_task(
        &app.db,
        "other project task",
        Some(app.db.last_insert_rowid()),
    )?;
    db::create_task(&app.db, "inbox task", None)?;
    app.refresh_projects()?;
    for section in ['1', '2', '3', '0'] {
        app.handle_key(KeyCode::Char(section))?;
        app.handle_key_event(KeyEvent::new(KeyCode::Char('D'), KeyModifiers::SHIFT))?;
        assert!(matches!(
            app.mode,
            Mode::Nuke {
                tasks: 3,
                projects: 2,
                ..
            }
        ));
        for ignored in ['q', 'y', 'n'] {
            assert!(!app.handle_key(KeyCode::Char(ignored))?);
            assert!(matches!(app.mode, Mode::Nuke { .. }));
            assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
        }
        app.handle_key(KeyCode::Esc)?;
        assert!(matches!(app.mode, Mode::Browse));
        assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
        assert_eq!(db::list_projects(&app.db)?.len(), 2);
    }
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('D'), KeyModifiers::SHIFT))?;
    assert!(matches!(&app.mode, Mode::Edit(None, text) if text.title == "D"));
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('2'))?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('D'))?;
    app.db.execute_batch("CREATE TRIGGER prevent_nuke BEFORE DELETE ON projects BEGIN SELECT RAISE(ABORT, 'blocked'); END;")?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Nuke { .. }));
    assert!(app.message.contains("Could not nuke"));
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
    assert_eq!(db::list_projects(&app.db)?.len(), 2);
    app.db.execute_batch("DROP TRIGGER prevent_nuke;")?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert!(app.tasks.is_empty() && app.projects.is_empty());
    assert!(db::list_tasks(&app.db, Filter::All)?.is_empty());
    assert!(db::list_projects(&app.db)?.is_empty());
    assert!(app.navigation_focused && !app.projects_focused && !app.commits_focused);
    assert_eq!(app.current_project, None);
    assert_eq!(app.selected_task, 0);
    assert_eq!(app.selected_project, 0);
    assert_eq!(app.selected_filter, 0);
    Ok(())
}

fn wait_for_sync(app: &mut App) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while app.sync_receiver.is_some() {
        assert!(std::time::Instant::now() < deadline, "sync timed out");
        app.poll_sync();
        thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn remote_controls_sync_in_background_and_block_unsafe_pulls() -> Result<()> {
    use std::{env, fs, process::Command, time::SystemTime};
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    let root = env::temp_dir().join(format!("cli-todo-app-sync-{stamp}"));
    fs::create_dir_all(&root)?;
    let remote = root.join("remote.git");
    assert!(Command::new("git")
        .args(["init", "--bare", "--quiet", "--initial-branch=main"])
        .arg(&remote)
        .output()?
        .status
        .success());
    let publisher_root = root.join("publisher");
    fs::create_dir_all(&publisher_root)?;
    let publisher_db = db::open(&publisher_root.join("tasks.sqlite3"))?;
    let publisher = History::new(&publisher_db).unwrap();
    publisher.set_remote(remote.to_str().unwrap())?;
    for args in [
        ["config", "user.name", "Todo Test"],
        ["config", "user.email", "todo@example.test"],
        ["config", "commit.gpgsign", "false"],
    ] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&publisher.directory)
            .args(args)
            .output()?
            .status
            .success());
    }
    db::save_task(&publisher_db, None, "remote task")?;
    publisher.commit(&publisher_db, "first checkpoint")?;
    publisher.push()?;
    let consumer = root.join("consumer");
    fs::create_dir_all(&consumer)?;
    let mut app = App::new_showing_all(db::open(&consumer.join("tasks.sqlite3"))?)?;
    app.handle_key(KeyCode::Char('3'))?;
    app.handle_key(KeyCode::Char('r'))?;
    for character in remote.to_str().unwrap().chars() {
        app.handle_key(KeyCode::Char(character))?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.remote_url, remote.to_str().unwrap());
    app.handle_key(KeyCode::Char('p'))?;
    assert!(app.sync_receiver.is_some());
    app.handle_key(KeyCode::Char('r'))?;
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key(KeyCode::Char('D'))?;
    assert!(matches!(app.mode, Mode::Browse));
    assert!(app.message.contains("Wait for sync"));
    assert!(!app.handle_key(KeyCode::Char('q'))?);
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('?'))?;
    wait_for_sync(&mut app);
    assert_eq!(app.tasks[0].title, "remote task", "{}", app.message);
    assert!(!app.uncommitted_changes);
    assert!(app.message.contains("pulled and applied"));
    assert!(matches!(app.mode, Mode::Help { .. }));
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('P'))?;
    wait_for_sync(&mut app);
    assert_eq!(
        app.message, "Todo checkpoints pushed",
        "push works from Inbox"
    );
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('p'))?;
    assert!(app.sync_receiver.is_none());
    assert!(app.message.contains("Commit your todo changes"));
    db::delete_task(&app.db, app.db.last_insert_rowid())?;
    app.update_commit_status();
    db::save_task(&publisher_db, None, "new remote task")?;
    publisher.commit(&publisher_db, "second checkpoint")?;
    publisher.push()?;
    app.handle_key(KeyCode::Char('p'))?;
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('y'))?;
    app.handle_key(KeyCode::Enter)?;
    wait_for_sync(&mut app);
    assert!(
        app.message.contains("changed during pull"),
        "{}",
        app.message
    );
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 2);
    assert_eq!(app.commits.len(), 1);
    app.handle_key(KeyCode::Char('3'))?;
    app.handle_key(KeyCode::Char('r'))?;
    app.handle_key(KeyCode::Esc)?;
    assert!(!app.remote_url.is_empty());
    app.mode = Mode::RemoteEdit(String::new());
    app.handle_key(KeyCode::Enter)?;
    assert!(app.remote_url.is_empty());
    app.handle_key(KeyCode::Char('P'))?;
    wait_for_sync(&mut app);
    assert!(app.message.contains("Configure origin"));
    drop(app);
    drop(publisher_db);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn commit_marker_and_no_changes_notification_follow_database_changes() -> Result<()> {
    use std::{env, fs, process::Command, time::SystemTime};
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    let root = env::temp_dir().join(format!("cli-todo-status-{stamp}"));
    fs::create_dir_all(&root)?;
    let path = root.join("tasks.sqlite3");
    let mut app = App::new_showing_all(db::open(&path)?)?;
    assert!(!app.uncommitted_changes);
    app.handle_key(KeyCode::Char('3'))?;
    app.handle_key(KeyCode::Char('c'))?;
    assert!(matches!(app.mode, Mode::NoChanges));
    assert!(app.message.is_empty());
    assert!(!root.join("history").exists());
    for ignored in ['q', 'c', 'y', 'n', '1'] {
        assert!(!app.handle_key(KeyCode::Char(ignored))?);
        assert!(matches!(app.mode, Mode::NoChanges));
    }
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert!(app.navigation_focused && app.commits_focused);
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.uncommitted_changes);
    let history = root.join("history");
    fs::create_dir_all(&history)?;
    for args in [
        vec!["init", "--quiet"],
        vec!["config", "user.name", "Todo Test"],
        vec!["config", "user.email", "todo@example.test"],
        vec!["config", "commit.gpgsign", "false"],
    ] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&history)
            .args(args)
            .output()?
            .status
            .success());
    }
    app.handle_key(KeyCode::Char('3'))?;
    app.handle_key(KeyCode::Char('c'))?;
    app.handle_key(KeyCode::Char('m'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse), "{}", app.message);
    assert!(!app.uncommitted_changes);
    app.handle_key(KeyCode::Char('c'))?;
    assert!(matches!(app.mode, Mode::NoChanges));
    assert_eq!(app.commits.len(), 1);
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert!(app.navigation_focused && app.commits_focused);
    drop(app);
    let mut app = App::new_showing_all(db::open(&path)?)?;
    assert!(!app.uncommitted_changes);
    assert_eq!(app.commits.len(), 1);
    assert!(!app.commits_focused);
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char(' '))?;
    assert!(app.uncommitted_changes);
    drop(app);
    let mut app = App::new_showing_all(db::open(&path)?)?;
    assert!(app.uncommitted_changes);
    app.history
        .as_ref()
        .unwrap()
        .set_remote("/not-contacted/remote.git")?;
    app.load_remote();
    let backup = root.join("backups/keep.sqlite3");
    fs::create_dir_all(backup.parent().unwrap())?;
    fs::write(&backup, "existing backup")?;
    app.handle_key(KeyCode::Char('D'))?;
    assert!(matches!(app.mode, Mode::Nuke { commits: 1, .. }));
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.history.as_ref().unwrap().list()?.len(), 1);
    assert_eq!(
        app.history.as_ref().unwrap().remote()?,
        "/not-contacted/remote.git"
    );
    app.db.execute_batch("CREATE TRIGGER prevent_nuke BEFORE DELETE ON tasks BEGIN SELECT RAISE(ABORT, 'blocked'); END;")?;
    app.handle_key(KeyCode::Char('D'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Nuke { .. }));
    assert!(app.message.contains("Could not nuke"));
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    assert_eq!(app.history.as_ref().unwrap().list()?.len(), 1);
    assert_eq!(
        app.history.as_ref().unwrap().remote()?,
        "/not-contacted/remote.git"
    );
    assert!(!fs::read_dir(&root)?.any(|entry| entry
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".nuke-history-")));
    app.db.execute_batch("DROP TRIGGER prevent_nuke;")?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.tasks.is_empty() && app.projects.is_empty());
    assert!(app.commits.is_empty());
    assert!(app.history.as_ref().unwrap().list()?.is_empty());
    assert!(app.history.as_ref().unwrap().remote()?.is_empty());
    assert!(app.remote_url.is_empty());
    assert!(!history.exists());
    assert_eq!(fs::read_to_string(&backup)?, "existing backup");
    assert!(!app.uncommitted_changes);
    drop(app);
    let app = App::new_showing_all(db::open(&path)?)?;
    assert!(app.tasks.is_empty() && app.projects.is_empty());
    assert!(app.commits.is_empty());
    assert!(app.remote_url.is_empty());
    assert!(!app.uncommitted_changes);
    drop(app);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn ctrl_s_saves_task_from_title() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('t'))?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.tasks[0].title, "t");
    Ok(())
}

#[test]
fn task_editor_toggles_fields_and_saves_multiline_descriptions() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('t'))?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Char('界'))?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('?'))?;
    app.handle_key(KeyCode::Backspace)?;
    app.handle_key(KeyCode::Char('c'))?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "t" && draft.description == "界\nc" && draft.focus == TaskField::Description)
    );
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL))?;
    assert!(matches!(app.mode, Mode::Edit(..)));
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.tasks[0].description, "界\nc");
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('e'))?;
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.title == "t" && draft.description == "界\nc" && draft.focus == TaskField::Title)
    );
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.tasks[0].description, "界\nc");
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Tab)?;
    assert!(matches!(&app.mode, Mode::Edit(_, draft) if draft.focus == TaskField::Title));
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].description, "界\nc!");
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Tab)?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))?;
    assert_eq!(app.message, "Title cannot be empty");
    assert!(
        matches!(&app.mode, Mode::Edit(_, draft) if draft.focus == TaskField::Title && draft.description == "x")
    );
    app.handle_key(KeyCode::Char('n'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?[1].description, "x");
    for description in [false, true] {
        app.handle_key(KeyCode::Char('a'))?;
        if description {
            app.handle_key(KeyCode::Tab)?;
        }
        app.handle_key(KeyCode::Char('z'))?;
        app.handle_key(KeyCode::Esc)?;
        assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 2);
    }
    Ok(())
}

#[test]
fn commit_shortcut_works_in_every_panel_and_preserves_focus() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    db::create_task(&app.db, "project task", Some(app.db.last_insert_rowid()))?;
    db::save_task(&app.db, None, "inbox task")?;
    app.refresh_projects()?;
    for section in ['1', '2', '3'] {
        for preview in [false, true] {
            app.handle_key(KeyCode::Char(section))?;
            if preview {
                app.handle_key(KeyCode::Char('0'))?;
            }
            let focus = (
                app.navigation_focused,
                app.projects_focused,
                app.commits_focused,
                app.current_project,
                app.selected_task,
                app.selected_project,
                app.selected_filter,
            );
            app.handle_key(KeyCode::Char('c'))?;
            assert!(matches!(&app.mode, Mode::CommitEdit(text) if text.is_empty()));
            app.handle_key(KeyCode::Char('c'))?;
            assert!(matches!(&app.mode, Mode::CommitEdit(text) if text == "c"));
            app.handle_key(KeyCode::Esc)?;
            assert!(matches!(app.mode, Mode::Browse));
            assert_eq!(
                focus,
                (
                    app.navigation_focused,
                    app.projects_focused,
                    app.commits_focused,
                    app.current_project,
                    app.selected_task,
                    app.selected_project,
                    app.selected_filter
                )
            );
        }
    }
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('c'))?;
    assert!(matches!(&app.mode, Mode::Edit(None, text) if text.title == "c"));
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 2);
    Ok(())
}

#[test]
fn commit_dialog_preserves_text_and_handles_errors_without_exiting() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('3'))?;
    assert!(app.commits_focused);
    app.handle_key(KeyCode::Char('c'))?;
    assert!(!app.handle_key(KeyCode::Char('q'))?);
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(&app.mode, Mode::CommitEdit(text) if text == "q"));
    assert!(app.message.contains("file-backed"));
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key(KeyCode::Enter)?;
    assert!(!app.navigation_focused);
    app.handle_key(KeyCode::Esc)?;
    assert!(app.navigation_focused && app.commits_focused);
    Ok(())
}

#[test]
fn left_cursor_previews_each_project_without_enter() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "inbox")?;
    db::save_project(&app.db, None, "First")?;
    let first = app.db.last_insert_rowid();
    db::create_task(&app.db, "first task", Some(first))?;
    db::save_project(&app.db, None, "Second")?;
    let second = app.db.last_insert_rowid();
    db::create_task(&app.db, "second task", Some(second))?;
    app.refresh_projects()?;
    app.handle_key(KeyCode::Char('2'))?;
    assert!(app.navigation_focused);
    assert_eq!(app.tasks[0].title, "first task");
    app.handle_key(KeyCode::Down)?;
    assert!(app.navigation_focused);
    assert_eq!(app.tasks[0].title, "second task");
    app.handle_key(KeyCode::Up)?;
    assert_eq!(app.tasks[0].title, "first task");
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.tasks[0].title, "first task");
    app.handle_key(KeyCode::Left)?;
    assert_eq!(app.tasks[0].title, "inbox");
    Ok(())
}

#[test]
fn projects_create_move_search_rename_and_confirm_deletion() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "keep unassigned")?;
    app.handle_key(KeyCode::Char('2'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.navigation_focused);
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(!app.message.is_empty());
    app.handle_key(KeyCode::Char('W'))?;
    app.handle_key(KeyCode::Enter)?;
    let project = app.projects[0].id;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.current_project, Some(project));
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key(KeyCode::Char('y'))?;
    app.handle_key(KeyCode::Enter)?;
    let task = app.tasks[0].id;
    assert_eq!(app.tasks[0].project_id, Some(project));
    app.handle_key(KeyCode::Char('m'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.tasks.len(), 1);
    app.handle_key(KeyCode::Char('m'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.tasks.is_empty());
    app.handle_key(KeyCode::Char('1'))?;
    search_actions(&mut app, "xy")?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[app.selected_task].id, task);
    app.handle_key(KeyCode::Char('m'))?;
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Enter)?;
    search_actions(&mut app, "xy")?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.current_project, Some(project));
    app.handle_key(KeyCode::Esc)?;
    assert!(app.task_view.is_none());
    app.handle_key(KeyCode::Esc)?;
    assert!(app.projects_focused);
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.projects[0].name, "W!");
    app.handle_key(KeyCode::Char('d'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.projects.len(), 1);
    app.handle_key(KeyCode::Char('d'))?;
    for ignored in ['y', 'n', 'q'] {
        assert!(!app.handle_key(KeyCode::Char(ignored))?);
        assert!(matches!(app.mode, Mode::ProjectDelete(_)));
        assert_eq!(app.projects.len(), 1);
    }
    app.handle_key(KeyCode::Enter)?;
    assert!(app.projects.is_empty());
    assert_eq!(app.current_project, None);
    assert!(app.tasks.is_empty());
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!(app.tasks[0].title, "keep unassigned");
    Ok(())
}

#[test]
fn tab_switches_panels_in_every_section_including_empty_lists() -> Result<()> {
    let mut app = app()?;
    for section in ['1', '2', '3'] {
        app.handle_key(KeyCode::Char(section))?;
        let context = (
            app.projects_focused,
            app.commits_focused,
            app.current_project,
        );
        app.selected_task = 2;
        app.selected_commit = 3;
        app.detail_scroll = 4;
        for key in [KeyCode::Tab, KeyCode::BackTab] {
            app.handle_key_event(KeyEvent::new(
                key,
                if key == KeyCode::BackTab {
                    KeyModifiers::SHIFT
                } else {
                    KeyModifiers::NONE
                },
            ))?;
            assert!(!app.navigation_focused);
            app.handle_key(key)?;
            assert!(app.navigation_focused);
            assert_eq!(
                (
                    app.projects_focused,
                    app.commits_focused,
                    app.current_project
                ),
                context
            );
            assert_eq!(
                (app.selected_task, app.selected_commit, app.detail_scroll),
                (2, 3, 4)
            );
        }
        app.handle_key(KeyCode::Enter)?;
        // Projects cannot be entered without a selected project; preserve that behavior.
        assert_eq!(app.navigation_focused, section == '2');
        app.handle_key(KeyCode::Esc)?;
        assert!(app.navigation_focused);
    }
    Ok(())
}

#[test]
fn number_keys_focus_sections_but_remain_text_in_dialogs() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('0'))?;
    assert!(!app.navigation_focused);
    app.handle_key(KeyCode::Char('1'))?;
    assert!(app.navigation_focused);
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('1'))?;
    assert!(matches!(&app.mode, Mode::Edit(None, text) if text.title == "01"));
    assert!(app.navigation_focused);
    app.handle_key(KeyCode::Esc)?;
    search_actions(&mut app, "01")?;
    assert!(matches!(&app.mode, Mode::Palette { query, .. } if query == "01"));
    assert!(app.navigation_focused);
    Ok(())
}

#[test]
fn palette_finds_tasks_outside_current_filter() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "Buy MILK")?;
    let id = app.db.last_insert_rowid();
    db::toggle_task(&app.db, id)?;
    app.select_filter(2)?;
    assert!(app.tasks.is_empty());
    search_actions(&mut app, "milk")?;
    let results = app.palette_results();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].1, Action::OpenTask(id));
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.selected_filter, ALL_FILTER);
    assert_eq!(app.tasks[app.selected_task].id, id);
    assert!(!app.navigation_focused);
    app.handle_key(KeyCode::Char('e'))?;
    assert!(matches!(app.mode, Mode::Edit(Some(task_id), _) if task_id == id));
    Ok(())
}

#[test]
fn palette_fuzzy_matches_and_ranks_best_match_first() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "Take it")?;
    db::save_task(&app.db, None, "Kitchen timer")?;
    let kitchen = app.db.last_insert_rowid();
    search_actions(&mut app, "KCHN")?;
    let labels: Vec<_> = app
        .palette_results()
        .into_iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(
        labels,
        ["Task: [ ] Kitchen timer"],
        "letters in order, gaps allowed"
    );
    app.handle_key(KeyCode::Esc)?;
    search_actions(&mut app, "kit")?;
    let labels: Vec<_> = app
        .palette_results()
        .into_iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(
        labels,
        ["Task: [ ] Kitchen timer", "Task: [ ] Take it"],
        "contiguous match outranks the earlier, scattered one"
    );
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[app.selected_task].id, kitchen);
    Ok(())
}

#[test]
fn palette_finds_and_opens_projects() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Home")?;
    db::save_project(&app.db, None, "Work Stuff")?;
    let work = app.db.last_insert_rowid();
    db::create_task(&app.db, "report", Some(work))?;
    let report = app.db.last_insert_rowid();
    db::save_task(&app.db, None, "inbox task")?;
    app.refresh_projects()?;
    app.select_filter(2)?;
    search_actions(&mut app, "work")?;
    let results = app.palette_results();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0, "Project: Work Stuff");
    assert_eq!(results[0].1, Action::OpenProject(work));
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.current_project, Some(work));
    assert_eq!(app.projects[app.selected_project].id, work);
    assert!(app.projects_focused);
    assert!(!app.navigation_focused);
    assert_eq!(app.selected_filter, ALL_FILTER);
    let tasks: Vec<_> = app.tasks.iter().map(|task| task.id).collect();
    assert_eq!(tasks, [report]);
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!(app.selected_filter, 2, "palette jumps keep Inbox state");
    assert_eq!(app.current_project, None);
    Ok(())
}

#[test]
fn palette_search_and_arrows_select_a_filter() -> Result<()> {
    let mut app = app()?;
    search_actions(&mut app, " GO TO INBOX ")?;
    assert_eq!(app.palette_actions().len(), 7);
    for _ in 0..10 {
        app.handle_key(KeyCode::Down)?;
    }
    assert!(matches!(app.mode, Mode::Palette { selected: 6, .. }));
    app.handle_key(KeyCode::Backspace)?;
    assert!(matches!(app.mode, Mode::Palette { selected: 0, .. }));
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Up)?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.selected_filter, ALL_FILTER);
    assert!(app.navigation_focused);
    search_actions(&mut app, "")?;
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert!(app.navigation_focused);
    Ok(())
}

#[test]
fn palette_goes_to_inbox_filter_section_from_projects_and_commits() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    let work = app.db.last_insert_rowid();
    db::create_task(&app.db, "project task", Some(work))?;
    db::save_task(&app.db, None, "inbox task")?;
    app.refresh_projects()?;
    app.handle_key(KeyCode::Char('2'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.current_project, Some(work));
    search_actions(&mut app, "go to inbox: pending")?;
    assert_eq!(app.palette_actions().len(), 1);
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.current_project, None);
    assert_eq!(app.selected_filter, 2);
    assert!(app.navigation_focused && !app.projects_focused);
    let titles: Vec<_> = app.tasks.iter().map(|task| task.title.as_str()).collect();
    assert_eq!(titles, ["project task", "inbox task"]);
    app.handle_key(KeyCode::Char('3'))?;
    search_actions(&mut app, "go to inbox: completed")?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.selected_filter, 3);
    assert!(app.navigation_focused && !app.commits_focused);
    assert!(app.tasks.is_empty());
    Ok(())
}

#[test]
fn palette_handles_no_matches_and_requires_enter_to_quit() -> Result<()> {
    let mut app = app()?;
    search_actions(&mut app, "")?;
    assert_eq!(
        app.palette_actions()
            .iter()
            .map(|(_, action)| *action)
            .collect::<Vec<_>>(),
        [
            Action::Add,
            Action::GoToInboxFilter(0),
            Action::GoToInboxFilter(1),
            Action::GoToInboxFilter(2),
            Action::GoToInboxFilter(3),
            Action::GoToInboxFilter(4),
            Action::GoToInboxFilter(5),
            Action::GoToInboxFilter(6),
            Action::ResetHistory,
            Action::Quit
        ]
    );
    app.handle_key(KeyCode::Char('z'))?;
    assert!(app.palette_actions().is_empty());
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Up)?;
    assert!(!app.handle_key(KeyCode::Enter)?);
    assert!(matches!(app.mode, Mode::Palette { selected: 0, .. }));
    app.handle_key(KeyCode::Esc)?;
    search_actions(&mut app, "q")?;
    assert_eq!(app.palette_actions(), [("Quit", Action::Quit)]);
    assert!(app.handle_key(KeyCode::Enter)?);
    Ok(())
}

#[test]
fn palette_reuses_task_actions_and_delete_confirmation() -> Result<()> {
    let mut app = app()?;
    search_actions(&mut app, "add")?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "x");
    assert!(app.navigation_focused);
    search_actions(&mut app, "edit")?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "x!");
    search_actions(&mut app, "complete")?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.tasks[0].done);
    search_actions(&mut app, "delete")?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Delete(_)));
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL))?;
    assert!(matches!(app.mode, Mode::Delete(_)));
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    app.handle_key(KeyCode::Esc)?;
    search_actions(&mut app, "delete")?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Enter)?;
    assert!(db::list_tasks(&app.db, Filter::All)?.is_empty());
    Ok(())
}

#[test]
fn palette_duplicates_the_selected_task_without_a_shortcut() -> Result<()> {
    let mut app = app()?;
    db::create_task(&app.db, "original", None)?;
    app.refresh_tasks()?;
    app.navigation_focused = false;
    search_actions(&mut app, "duplicate")?;
    app.handle_key(KeyCode::Enter)?;
    let titles: Vec<_> = app.tasks.iter().map(|task| task.title.as_str()).collect();
    assert_eq!(titles, ["original", "original"]);
    assert_eq!(app.message, "Duplicated task");
    assert!(app.uncommitted_changes);
    Ok(())
}

#[test]
fn control_keys_preserve_drafts_and_do_not_run_plain_shortcuts() -> Result<()> {
    let mut app = app()?;
    let ctrl_k = KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL);
    app.handle_key_event(KeyEvent::new_with_kind(
        KeyCode::Char('k'),
        KeyModifiers::CONTROL,
        KeyEventKind::Release,
    ))?;
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE))?;
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key_event(ctrl_k)?;
    app.handle_key_event(ctrl_k)?;
    assert!(matches!(app.mode, Mode::Browse));
    for character in ['a', 'q', 'd'] {
        assert!(!app.handle_key_event(KeyEvent::new(
            KeyCode::Char(character),
            KeyModifiers::CONTROL
        ))?);
    }
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key_event(ctrl_k)?;
    assert!(matches!(&app.mode, Mode::Edit(None, text) if text.title == "x"));
    app.handle_key(KeyCode::Esc)?;
    assert!(app.tasks.is_empty());
    Ok(())
}

#[test]
fn editing_validates_titles_and_keeps_shortcuts_as_text() -> Result<()> {
    let mut app = app()?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.message, "Title cannot be empty");
    assert!(matches!(app.mode, Mode::Edit(..)));
    assert!(!app.handle_key(KeyCode::Char('q'))?);
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Backspace)?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "q");

    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Char('!'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].title, "q!");
    assert!(app.handle_key(KeyCode::Char('q'))?);
    Ok(())
}

#[test]
fn escape_discards_new_and_edited_titles() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "original")?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('x'))?;
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.tasks.len(), 1);
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('e'))?;
    app.handle_key(KeyCode::Backspace)?;
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(db::list_tasks(&app.db, Filter::All)?[0].title, "original");
    Ok(())
}

#[test]
fn horizontal_arrows_only_switch_left_sections() -> Result<()> {
    let mut app = app()?;
    let filter = app.selected_filter;
    for key in [KeyCode::Right, KeyCode::Left] {
        for _ in 0..2 {
            app.handle_key(key)?;
            assert!(app.navigation_focused);
            assert!(app.projects_focused || app.commits_focused);
        }
        app.handle_key(key)?;
        assert!(app.navigation_focused && !app.projects_focused && !app.commits_focused);
        assert_eq!(app.selected_filter, filter);
    }
    app.handle_key(KeyCode::Enter)?;
    for key in [KeyCode::Left, KeyCode::Right] {
        app.handle_key(key)?;
        assert!(!app.navigation_focused);
        assert_eq!(app.selected_filter, filter);
    }
    Ok(())
}

#[test]
fn navigation_wraps_filters_and_clamps_task_selection() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "first")?;
    db::save_task(&app.db, None, "second")?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Up)?;
    assert_eq!(app.selected_filter, 0);
    assert!(app.tasks.is_empty(), "undated tasks are not due today");
    app.handle_key(KeyCode::Up)?;
    assert_eq!(app.selected_filter, 6);
    assert!(app.tasks.is_empty());
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Down)?;
    assert_eq!(app.selected_filter, ALL_FILTER);
    app.handle_key(KeyCode::Enter)?;
    assert!(!app.navigation_focused);
    app.handle_key(KeyCode::Up)?;
    assert_eq!(app.selected_task, 0);
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Down)?;
    assert_eq!(app.selected_task, 1);
    app.handle_key(KeyCode::Esc)?;
    assert!(app.navigation_focused);
    app.handle_key(KeyCode::Down)?;
    assert_eq!(app.selected_filter, 2);
    assert_eq!(app.selected_task, 0);
    app.handle_key(KeyCode::Up)?;
    assert_eq!(app.selected_filter, ALL_FILTER);
    Ok(())
}

#[test]
fn completion_refreshes_filtered_tasks() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "task")?;
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char(' '))?;
    assert!(app.tasks.is_empty());
    assert_eq!(app.selected_task, 0);
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Down)?;
    assert!(app.tasks[0].done);
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char(' '))?;
    assert!(app.tasks.is_empty());
    Ok(())
}

#[test]
fn deletion_requires_confirmation() -> Result<()> {
    let mut app = app()?;
    db::save_task(&app.db, None, "task")?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('d'))?;
    assert!(matches!(app.mode, Mode::Browse));
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Char('d'))?;
    for ignored in ['y', 'n', 'q'] {
        assert!(!app.handle_key(KeyCode::Char(ignored))?);
        assert!(matches!(app.mode, Mode::Delete(_)));
        assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    }
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 1);
    app.handle_key(KeyCode::Char('d'))?;
    app.handle_key(KeyCode::Enter)?;
    assert!(app.tasks.is_empty());
    assert_eq!(app.selected_task, 0);
    for key in [
        KeyCode::Down,
        KeyCode::Enter,
        KeyCode::Char('e'),
        KeyCode::Char('d'),
        KeyCode::Char(' '),
    ] {
        app.handle_key(key)?;
    }
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.selected_task, 0);
    Ok(())
}

#[test]
fn d_on_inbox_completed_filter_deletes_all_completed_tasks_after_confirmation() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    let project = app.db.last_insert_rowid();
    for (title, project) in [
        ("done", None),
        ("done in project", Some(project)),
        ("pending", None),
    ] {
        db::create_task(&app.db, title, project)?;
    }
    let tasks = db::list_tasks(&app.db, Filter::All)?;
    db::toggle_task(&app.db, tasks[0].id)?;
    db::toggle_task(&app.db, tasks[1].id)?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('d'))?;
    assert!(matches!(app.mode, Mode::Browse), "other filters ignore d");
    keys(&mut app, &[KeyCode::Down, KeyCode::Down])?;
    app.handle_key(KeyCode::Char('d'))?;
    assert!(matches!(app.mode, Mode::DeleteCompleted(2)));
    for ignored in ['y', 'n', 'q'] {
        assert!(!app.handle_key(KeyCode::Char(ignored))?);
        assert!(matches!(app.mode, Mode::DeleteCompleted(2)));
    }
    app.handle_key(KeyCode::Esc)?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(db::list_tasks(&app.db, Filter::All)?.len(), 3);
    keys(&mut app, &[KeyCode::Char('d'), KeyCode::Enter])?;
    assert!(matches!(app.mode, Mode::Browse));
    assert!(app.tasks.is_empty());
    let remaining = db::list_tasks(&app.db, Filter::All)?;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].title, "pending");
    app.handle_key(KeyCode::Char('d'))?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.message, "No completed tasks to delete");
    Ok(())
}

#[test]
fn alt_j_and_k_reorder_tasks_and_focused_subtasks() -> Result<()> {
    let mut app = app()?;
    let child = |title: &str| SubtaskDraft {
        id: None,
        done: false,
        draft: TaskDraft {
            title: title.into(),
            ..TaskDraft::default()
        },
    };
    db::save_task_tree(
        &app.db,
        None,
        &TaskDraft {
            title: "first".into(),
            subtasks: vec![child("child a"), child("child b")],
            ..TaskDraft::default()
        },
        None,
    )?;
    for title in ["second", "third"] {
        db::save_task_details(&app.db, None, title, "", None)?;
    }
    app.refresh_tasks()?;
    let alt = |app: &mut App, character| {
        app.handle_key_event(KeyEvent::new(KeyCode::Char(character), KeyModifiers::ALT))
    };
    let titles = |tasks: &[crate::types::Task]| -> Vec<String> {
        tasks.iter().map(|task| task.title.clone()).collect()
    };
    alt(&mut app, 'j')?;
    assert_eq!(titles(&app.tasks), ["first", "second", "third"]);
    app.handle_key(KeyCode::Char('0'))?;
    alt(&mut app, 'k')?;
    assert_eq!(titles(&app.tasks), ["first", "second", "third"]);
    alt(&mut app, 'j')?;
    alt(&mut app, 'j')?;
    assert_eq!(titles(&app.tasks), ["second", "third", "first"]);
    assert_eq!(app.selected_task, 2);
    alt(&mut app, 'j')?;
    assert_eq!(app.selected_task, 2);
    alt(&mut app, 'k')?;
    assert_eq!(titles(&app.tasks), ["second", "first", "third"]);
    assert_eq!(app.selected_task, 1);
    assert!(app.uncommitted_changes);
    app.handle_key(KeyCode::Enter)?;
    alt(&mut app, 'j')?;
    assert_eq!(titles(&app.tasks), ["second", "first", "third"]);
    app.handle_key(KeyCode::Right)?;
    alt(&mut app, 'j')?;
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(titles(&view.children), ["child b", "child a"]);
    assert_eq!(view.selected_child, 1);
    let id = view.task.id;
    assert_eq!(
        db::task_draft(&app.db, id)?
            .subtasks
            .iter()
            .map(|child| child.draft.title.as_str())
            .collect::<Vec<_>>(),
        ["child b", "child a"]
    );
    Ok(())
}

#[test]
fn completed_subtasks_sort_below_pending_ones_and_keep_their_place() -> Result<()> {
    let mut app = app()?;
    create_task(&mut app, "parent")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    for title in ["a", "b", "c"] {
        create_task(&mut app, title)?;
    }
    let children = |app: &App| -> Vec<String> {
        let view = app.task_view.as_ref().unwrap();
        view.children
            .iter()
            .map(|task| task.title.clone())
            .collect()
    };
    let alt = |app: &mut App, character| {
        app.handle_key_event(KeyEvent::new(KeyCode::Char(character), KeyModifiers::ALT))
    };
    keys(&mut app, &[KeyCode::Right, KeyCode::Up, KeyCode::Up])?;
    app.handle_key(KeyCode::Char(' '))?;
    assert_eq!(children(&app), ["b", "c", "a"]);
    assert_eq!(app.task_view.as_ref().unwrap().selected_child, 0);
    app.db.execute(
        "UPDATE tasks SET completed_at='2000-01-01 00:00:00.000' WHERE title='a'",
        [],
    )?;
    app.handle_key(KeyCode::Char(' '))?;
    assert_eq!(children(&app), ["c", "b", "a"], "newest completion first");
    for (key, character) in [(KeyCode::Down, 'k'), (KeyCode::Up, 'j')] {
        app.handle_key(key)?;
        alt(&mut app, character)?;
        assert_eq!(
            app.message,
            "Completed tasks stay ordered by completion date"
        );
        assert_eq!(children(&app), ["c", "b", "a"]);
    }
    keys(
        &mut app,
        &[KeyCode::Down, KeyCode::Down, KeyCode::Char(' ')],
    )?;
    assert_eq!(
        children(&app),
        ["a", "c", "b"],
        "reopened keeps manual order"
    );
    Ok(())
}

#[test]
fn alt_j_and_k_reorder_projects_in_the_projects_panel() -> Result<()> {
    let mut app = app()?;
    for name in ["A", "B", "C"] {
        db::save_project(&app.db, None, name)?;
    }
    app.refresh_projects()?;
    let alt = |app: &mut App, character| {
        app.handle_key_event(KeyEvent::new(KeyCode::Char(character), KeyModifiers::ALT))
    };
    let names = |app: &App| -> Vec<String> {
        app.projects
            .iter()
            .map(|project| project.name.clone())
            .collect()
    };
    app.handle_key(KeyCode::Char('1'))?;
    alt(&mut app, 'j')?;
    assert_eq!(names(&app), ["A", "B", "C"]);
    app.handle_key(KeyCode::Char('2'))?;
    let first = app.projects[0].id;
    assert_eq!(app.current_project, Some(first));
    alt(&mut app, 'k')?;
    assert_eq!(names(&app), ["A", "B", "C"]);
    alt(&mut app, 'j')?;
    alt(&mut app, 'j')?;
    assert_eq!(names(&app), ["B", "C", "A"]);
    assert_eq!(app.selected_project, 2);
    assert_eq!(app.current_project, Some(first));
    alt(&mut app, 'j')?;
    assert_eq!(app.selected_project, 2);
    alt(&mut app, 'k')?;
    assert_eq!(names(&app), ["B", "A", "C"]);
    assert_eq!(app.selected_project, 1);
    assert!(app.uncommitted_changes);
    let saved: Vec<String> = db::list_projects(&app.db)?
        .into_iter()
        .map(|project| project.name)
        .collect();
    assert_eq!(saved, ["B", "A", "C"]);
    let alt_arrow =
        |app: &mut App, key| app.handle_key_event(KeyEvent::new(key, KeyModifiers::ALT));
    alt_arrow(&mut app, KeyCode::Up)?;
    assert_eq!(names(&app), ["A", "B", "C"]);
    assert_eq!(app.selected_project, 0);
    alt_arrow(&mut app, KeyCode::Down)?;
    assert_eq!(names(&app), ["B", "A", "C"]);
    assert_eq!(app.selected_project, 1);
    app.handle_key(KeyCode::Enter)?;
    alt(&mut app, 'j')?;
    assert_eq!(names(&app), ["B", "A", "C"]);
    Ok(())
}

#[test]
fn subtasks_follow_the_shown_lists_sort_and_reorder_only_in_manual_order() -> Result<()> {
    let mut app = app()?;
    create_task(&mut app, "parent")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Enter)?;
    for title in ["a", "b", "c"] {
        create_task(&mut app, title)?;
    }
    let children = |app: &App| -> Vec<String> {
        let view = app.task_view.as_ref().unwrap();
        view.children
            .iter()
            .map(|task| task.title.clone())
            .collect()
    };
    keys(
        &mut app,
        &[
            KeyCode::Char('r'),
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    )?;
    assert_eq!(app.sort, Sort::CreatedDesc);
    assert_eq!(children(&app), ["c", "b", "a"]);
    keys(&mut app, &[KeyCode::Right, KeyCode::Up, KeyCode::Char(' ')])?;
    assert_eq!(children(&app), ["c", "a", "b"], "completed still sink");
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::ALT))?;
    assert_eq!(
        app.message,
        "Press r and choose Manual order to reorder tasks"
    );
    assert_eq!(children(&app), ["c", "a", "b"]);
    Ok(())
}

#[test]
fn filter_popup_only_filters_projects() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    let work = app.db.last_insert_rowid();
    db::create_task(&app.db, "pending work", Some(work))?;
    db::create_task(&app.db, "done work", Some(work))?;
    db::toggle_task(&app.db, app.db.last_insert_rowid())?;
    app.refresh_projects()?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    app.handle_key(KeyCode::Char('f'))?;
    assert!(
        matches!(app.mode, Mode::Browse),
        "Inbox has no filter popup"
    );
    assert_eq!(app.message, "Choose Inbox filters in the left panel");
    search_actions(&mut app, "filter")?;
    assert!(app.palette_actions().is_empty(), "Inbox hides Filter tasks");
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('2'))?;
    search_actions(&mut app, "filter")?;
    assert_eq!(app.palette_actions(), [("Filter tasks", Action::Filter)]);
    app.handle_key(KeyCode::Enter)?;
    assert!(matches!(
        app.mode,
        Mode::Filter {
            selected: ALL_FILTER
        }
    ));
    app.handle_key(KeyCode::Esc)?;
    app.handle_key(KeyCode::Char('f'))?;
    assert!(matches!(
        app.mode,
        Mode::Filter {
            selected: ALL_FILTER
        }
    ));
    keys(&mut app, &[KeyCode::Up; 3])?;
    assert!(matches!(app.mode, Mode::Filter { selected: 0 }));
    keys(&mut app, &[KeyCode::Down; 8])?;
    assert!(matches!(app.mode, Mode::Filter { selected: 6 }));
    app.handle_key(KeyCode::Esc)?;
    assert_eq!(app.selected_filter, ALL_FILTER, "Esc keeps the filter");
    assert_eq!(titles(&app), ["pending work", "done work"]);
    keys(
        &mut app,
        &[KeyCode::Char('f'), KeyCode::Down, KeyCode::Enter],
    )?;
    assert_eq!(titles(&app), ["pending work"]);
    assert!(
        !app.navigation_focused,
        "choosing a filter focuses its tasks"
    );
    keys(
        &mut app,
        &[KeyCode::Char('f'), KeyCode::Down, KeyCode::Enter],
    )?;
    assert_eq!(titles(&app), ["done work"]);
    assert_eq!(app.current_project, Some(work));
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!(
        app.selected_filter, ALL_FILTER,
        "Inbox keeps its own filter"
    );
    Ok(())
}

#[test]
fn sort_popup_orders_pending_tasks_and_limits_reordering_to_manual_order() -> Result<()> {
    let mut app = app()?;
    for title in ["first", "second", "third"] {
        db::save_task(&app.db, None, title)?;
    }
    app.refresh_tasks()?;
    let first = app.tasks[0].id;
    db::swap_tasks(&app.db, first, app.tasks[1].id)?;
    db::toggle_task(&app.db, app.tasks[2].id)?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('0'))?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    let alt = |app: &mut App, character| {
        app.handle_key_event(KeyEvent::new(KeyCode::Char(character), KeyModifiers::ALT))
    };
    assert_eq!(titles(&app), ["second", "first", "third"]);
    keys(&mut app, &[KeyCode::Char('r'), KeyCode::Down, KeyCode::Esc])?;
    assert_eq!(app.sort, Sort::Manual, "Esc keeps the order");
    app.handle_key(KeyCode::Down)?;
    alt(&mut app, 'j')?;
    assert_eq!(
        app.message,
        "Completed tasks stay ordered by completion date"
    );
    assert_eq!(titles(&app), ["second", "first", "third"]);
    keys(
        &mut app,
        &[KeyCode::Char('r'), KeyCode::Down, KeyCode::Enter],
    )?;
    assert_eq!(app.sort, Sort::CreatedAsc);
    assert_eq!(titles(&app), ["first", "second", "third"]);
    assert_eq!(app.selected_task, 0);
    keys(
        &mut app,
        &[KeyCode::Char('r'), KeyCode::Down, KeyCode::Enter],
    )?;
    assert_eq!(app.sort, Sort::CreatedDesc);
    assert_eq!(titles(&app), ["second", "first", "third"]);
    alt(&mut app, 'j')?;
    assert_eq!(
        app.message,
        "Press r and choose Manual order to reorder tasks"
    );
    assert_eq!(titles(&app), ["second", "first", "third"]);
    keys(
        &mut app,
        &[KeyCode::Char('r'), KeyCode::Up, KeyCode::Up, KeyCode::Enter],
    )?;
    assert_eq!(app.sort, Sort::Manual);
    alt(&mut app, 'j')?;
    assert_eq!(titles(&app), ["first", "second", "third"]);
    let alt_arrow =
        |app: &mut App, key| app.handle_key_event(KeyEvent::new(key, KeyModifiers::ALT));
    alt_arrow(&mut app, KeyCode::Up)?;
    assert_eq!(titles(&app), ["second", "first", "third"]);
    assert_eq!(app.selected_task, 0);
    alt_arrow(&mut app, KeyCode::Down)?;
    assert_eq!(titles(&app), ["first", "second", "third"]);
    assert_eq!(app.selected_task, 1);
    Ok(())
}

#[test]
fn priority_order_reorders_tasks_within_their_priority() -> Result<()> {
    let mut app = app()?;
    for title in ["a", "b", "c", "d"] {
        db::save_task(&app.db, None, title)?;
    }
    for (id, priority) in [(1, 1), (3, 1), (4, 2)] {
        db::set_priority(&app.db, id, Some(priority))?;
    }
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('0'))?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    let alt_j =
        |app: &mut App| app.handle_key_event(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::ALT));
    keys(
        &mut app,
        &[
            KeyCode::Char('r'),
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    )?;
    assert_eq!(app.sort, Sort::Priority);
    assert_eq!(titles(&app), ["a", "c", "d", "b"]);
    alt_j(&mut app)?;
    assert_eq!(titles(&app), ["c", "a", "d", "b"]);
    assert_eq!(app.selected_task, 1);
    alt_j(&mut app)?;
    assert_eq!(
        app.message,
        "Priority order only reorders tasks of the same priority"
    );
    assert_eq!(titles(&app), ["c", "a", "d", "b"]);
    keys(
        &mut app,
        &[
            KeyCode::Char('r'),
            KeyCode::Up,
            KeyCode::Up,
            KeyCode::Up,
            KeyCode::Enter,
        ],
    )?;
    assert_eq!(app.sort, Sort::Manual);
    assert_eq!(titles(&app), ["c", "b", "a", "d"], "the swap carries over");
    Ok(())
}

#[test]
fn due_date_order_reorders_tasks_due_the_same_day() -> Result<()> {
    let mut app = app()?;
    for title in ["a", "b", "c", "d"] {
        db::save_task(&app.db, None, title)?;
    }
    app.db.execute_batch(
        "UPDATE tasks SET due_date='2030-12-31' WHERE id=1;
         UPDATE tasks SET due_date='2028-02-29' WHERE id IN (3,4);",
    )?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('0'))?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    let alt_j =
        |app: &mut App| app.handle_key_event(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::ALT));
    keys(
        &mut app,
        &[
            KeyCode::Char('r'),
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    )?;
    assert_eq!(app.sort, Sort::DueDate);
    assert_eq!(titles(&app), ["c", "d", "a", "b"]);
    alt_j(&mut app)?;
    assert_eq!(titles(&app), ["d", "c", "a", "b"]);
    alt_j(&mut app)?;
    assert_eq!(
        app.message,
        "Due date order only reorders tasks due the same day"
    );
    assert_eq!(titles(&app), ["d", "c", "a", "b"]);
    Ok(())
}

#[test]
fn each_list_keeps_its_own_sort() -> Result<()> {
    let mut app = app()?;
    for name in ["Work", "Home"] {
        db::save_project(&app.db, None, name)?;
    }
    for (title, project) in [("work a", 1), ("work b", 1), ("home a", 2), ("home b", 2)] {
        db::create_task(&app.db, title, Some(project))?;
    }
    app.refresh_projects()?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    keys(&mut app, &[KeyCode::Char('2'), KeyCode::Char('r')])?;
    keys(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Enter])?;
    assert_eq!(titles(&app), ["work b", "work a"]);
    keys(&mut app, &[KeyCode::Char('2'), KeyCode::Down])?;
    assert_eq!(
        app.sort,
        Sort::Manual,
        "Home is not sorted by Work's choice"
    );
    assert_eq!(titles(&app), ["home a", "home b"]);
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!(
        app.sort,
        Sort::Manual,
        "Inbox is not sorted by Work's choice"
    );
    keys(
        &mut app,
        &[KeyCode::Char('r'), KeyCode::Down, KeyCode::Enter],
    )?;
    assert_eq!(app.sort, Sort::CreatedAsc);
    app.handle_key(KeyCode::Up)?;
    assert_eq!(app.selected_filter, 0);
    assert_eq!(
        app.sort,
        Sort::Manual,
        "Today is not sorted by All's choice"
    );
    app.handle_key(KeyCode::Down)?;
    assert_eq!(app.sort, Sort::CreatedAsc, "All keeps its sort");
    keys(&mut app, &[KeyCode::Char('2'), KeyCode::Up])?;
    assert_eq!(app.sort, Sort::CreatedDesc, "Work keeps its sort");
    assert_eq!(titles(&app), ["work b", "work a"]);
    Ok(())
}

#[test]
fn today_is_the_default_inbox_filter_and_projects_open_on_all() -> Result<()> {
    let today = chrono::Local::now().date_naive();
    let db = db::open(Path::new(":memory:"))?;
    db::save_project(&db, None, "Work")?;
    let work = db.last_insert_rowid();
    for (title, due, project) in [
        ("due today", today.to_string(), Some(work)),
        ("overdue", (today - chrono::Days::new(3)).to_string(), None),
        (
            "later",
            (today + chrono::Days::new(3)).to_string(),
            Some(work),
        ),
        ("undated", String::new(), None),
    ] {
        db::save_task_tree(
            &db,
            None,
            &TaskDraft {
                title: title.into(),
                due_date: due,
                ..TaskDraft::default()
            },
            project,
        )?;
    }
    let mut app = App::new(db)?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    assert_eq!(FILTERS[app.selected_filter].1, Filter::Today);
    assert_eq!(titles(&app), ["due today", "overdue"]);
    app.handle_key(KeyCode::Char('2'))?;
    assert_eq!(app.selected_filter, ALL_FILTER);
    assert_eq!(titles(&app), ["due today", "later"]);
    app.handle_key(KeyCode::Char('1'))?;
    app.select_filter(0)?;
    app.handle_key(KeyCode::Char('a'))?;
    for character in "no date".chars() {
        app.handle_key(KeyCode::Char(character))?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.message, "Added to All — not due today");
    assert_eq!(titles(&app), ["due today", "overdue"]);
    app.handle_key(KeyCode::Char('a'))?;
    for character in "call bob today".chars() {
        app.handle_key(KeyCode::Char(character))?;
    }
    app.handle_key(KeyCode::Enter)?;
    assert!(app.message.is_empty());
    assert_eq!(titles(&app), ["due today", "overdue", "call bob"]);
    Ok(())
}

#[test]
fn today_opens_due_subtasks_directly_and_esc_returns_to_the_list() -> Result<()> {
    let today = chrono::Local::now().date_naive().to_string();
    let db = db::open(Path::new(":memory:"))?;
    let draft = |title: &str, due: &str, subtasks| TaskDraft {
        title: title.into(),
        due_date: due.into(),
        subtasks,
        ..TaskDraft::default()
    };
    let subtask = |draft| SubtaskDraft {
        id: None,
        done: false,
        draft,
    };
    db::save_task_tree(&db, None, &draft("due today", &today, vec![]), None)?;
    db::save_task_tree(
        &db,
        None,
        &draft(
            "launch",
            "",
            vec![subtask(draft("write copy", &today, vec![]))],
        ),
        None,
    )?;
    let mut app = App::new(db)?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    assert_eq!(titles(&app), ["due today", "write copy"]);
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Down)?;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::ALT))?;
    assert_eq!(app.message, "Reorder subtasks inside their parent task");
    assert_eq!(titles(&app), ["due today", "write copy"]);
    app.handle_key(KeyCode::Enter)?;
    let view = app.task_view.as_ref().expect("subtask opens");
    assert_eq!(view.task.title, "write copy");
    assert_eq!(view.parent_title.as_deref(), Some("launch"));
    app.handle_key(KeyCode::Esc)?;
    assert!(
        app.task_view.is_none(),
        "Esc returns to Today, not the parent"
    );
    assert_eq!(titles(&app), ["due today", "write copy"]);
    Ok(())
}

#[test]
fn inbox_restores_its_filter_and_row_after_visiting_projects() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    let work = app.db.last_insert_rowid();
    for title in ["first", "second", "third"] {
        db::save_task(&app.db, None, title)?;
    }
    db::create_task(&app.db, "project task", Some(work))?;
    app.refresh_projects()?;
    app.handle_key(KeyCode::Down)?;
    assert_eq!(app.selected_filter, 2, "Pending");
    app.handle_key(KeyCode::Enter)?;
    app.handle_key(KeyCode::Down)?;
    app.handle_key(KeyCode::Down)?;
    let inbox = (app.selected_filter, app.selected_task);
    assert_eq!(inbox, (2, 2));
    app.handle_key(KeyCode::Char('2'))?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.selected_filter, ALL_FILTER);
    assert_eq!(app.selected_task, 0);
    app.handle_key(KeyCode::Char('3'))?;
    app.handle_key(KeyCode::Char('2'))?;
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!((app.selected_filter, app.selected_task), inbox);
    assert_eq!(app.current_project, None);
    app.handle_key(KeyCode::Char('3'))?;
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!(
        (app.selected_filter, app.selected_task),
        inbox,
        "Commits keeps Inbox state"
    );
    search_actions(&mut app, "project task")?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.current_project, Some(work));
    app.handle_key(KeyCode::Char('1'))?;
    assert_eq!(
        (app.selected_filter, app.selected_task),
        inbox,
        "palette jumps keep Inbox state"
    );
    Ok(())
}

#[test]
fn p_pulls_and_shift_p_pushes_from_every_browsing_panel() -> Result<()> {
    let mut app = app()?;
    db::save_project(&app.db, None, "Work")?;
    db::create_task(&app.db, "task", Some(app.db.last_insert_rowid()))?;
    app.refresh_projects()?;
    let panels: [&[KeyCode]; 6] = [
        &[KeyCode::Char('1')],
        &[KeyCode::Char('0')],
        &[KeyCode::Char('0'), KeyCode::Enter],
        &[KeyCode::Char('2')],
        &[KeyCode::Char('3')],
        &[KeyCode::Char('3'), KeyCode::Enter],
    ];
    for keys in panels {
        for (key, expected) in [
            ('p', "Commit your todo changes before pulling"),
            ('P', "Todo history requires a file-backed database"),
        ] {
            app.handle_key(KeyCode::Char('1'))?;
            for key in keys {
                app.handle_key(*key)?;
            }
            app.handle_key(KeyCode::Char(key))?;
            assert_eq!(app.message, expected, "{key} after {keys:?}");
            assert!(matches!(app.mode, Mode::Browse));
        }
    }
    app.handle_key(KeyCode::Char('1'))?;
    app.handle_key(KeyCode::Char('a'))?;
    app.handle_key(KeyCode::Char('p'))?;
    app.handle_key(KeyCode::Char('P'))?;
    assert!(matches!(&app.mode, Mode::Edit(None, draft) if draft.title == "pP"));
    Ok(())
}

#[test]
fn bang_and_palette_open_priority_popup_for_the_hovered_task_or_subtask() -> Result<()> {
    let mut app = app()?;
    search_actions(&mut app, "set priority")?;
    assert!(app.palette_actions().is_empty(), "hidden without a task");
    app.handle_key(KeyCode::Esc)?;
    create_task(&mut app, "parent")?;
    app.handle_key(KeyCode::Char('0'))?;
    app.handle_key(KeyCode::Char('!'))?;
    assert!(
        matches!(app.mode, Mode::Priority { selected: 3, .. }),
        "unset tasks start on No priority"
    );
    app.handle_key(KeyCode::Down)?;
    assert!(
        matches!(app.mode, Mode::Priority { selected: 0, .. }),
        "Down wraps from No priority to P1"
    );
    app.handle_key(KeyCode::Up)?;
    assert!(
        matches!(app.mode, Mode::Priority { selected: 3, .. }),
        "Up wraps from P1 to No priority"
    );
    keys(&mut app, &[KeyCode::Up, KeyCode::Esc])?;
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.tasks[0].priority, None, "Esc keeps the priority");
    keys(
        &mut app,
        &[KeyCode::Char('!'), KeyCode::Up, KeyCode::Up, KeyCode::Enter],
    )?;
    assert_eq!(app.tasks[0].priority, Some(2));
    app.handle_key(KeyCode::Char('!'))?;
    assert!(
        matches!(app.mode, Mode::Priority { selected: 1, .. }),
        "the popup starts on the current priority"
    );
    keys(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Enter])?;
    assert_eq!(app.tasks[0].priority, None);

    app.handle_key(KeyCode::Enter)?;
    create_task(&mut app, "child")?;
    app.handle_key(KeyCode::Right)?;
    keys(
        &mut app,
        &[
            KeyCode::Char('!'),
            KeyCode::Up,
            KeyCode::Up,
            KeyCode::Up,
            KeyCode::Enter,
        ],
    )?;
    let view = app.task_view.as_ref().unwrap();
    assert_eq!(view.children[0].priority, Some(1));
    assert_eq!(view.task.priority, None);

    search_actions(&mut app, "set priority")?;
    app.handle_key(KeyCode::Enter)?;
    assert!(
        matches!(app.mode, Mode::Priority { selected: 0, .. }),
        "the palette opens the popup on the current priority"
    );
    keys(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Enter])?;
    assert_eq!(
        app.task_view.as_ref().unwrap().children[0].priority,
        Some(3)
    );
    Ok(())
}

#[test]
fn palette_clears_due_date_and_priority_of_the_hovered_task() -> Result<()> {
    let mut app = app()?;
    search_actions(&mut app, "clear")?;
    assert!(app.palette_actions().is_empty(), "hidden without a task");
    app.handle_key(KeyCode::Esc)?;
    db::save_task_tree(
        &app.db,
        None,
        &TaskDraft {
            title: "task".into(),
            due_date: "2030-01-01".into(),
            priority: Some(1),
            ..TaskDraft::default()
        },
        None,
    )?;
    app.refresh_tasks()?;
    app.handle_key(KeyCode::Char('0'))?;

    search_actions(&mut app, "clear due date")?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].due_date, None);
    assert_eq!(app.tasks[0].priority, Some(1), "priority is untouched");

    search_actions(&mut app, "clear priority")?;
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(app.tasks[0].priority, None);
    Ok(())
}

#[test]
fn inbox_priority_filters_list_unfinished_matches_and_explain_hidden_new_tasks() -> Result<()> {
    let mut app = app()?;
    for title in ["urgent", "unset", "done urgent", "minor"] {
        db::save_task(&app.db, None, title)?;
    }
    for (id, priority) in [(1, 1), (3, 1), (4, 3)] {
        db::set_priority(&app.db, id, Some(priority))?;
    }
    db::toggle_task(&app.db, 3)?;
    let titles =
        |app: &App| -> Vec<String> { app.tasks.iter().map(|task| task.title.clone()).collect() };
    app.handle_key(KeyCode::Char('1'))?;
    app.select_filter(3)?;
    app.handle_key(KeyCode::Down)?;
    assert_eq!(FILTERS[app.selected_filter], ("P1", Filter::Priority(1)));
    assert_eq!(titles(&app), ["urgent"]);
    create_task(&mut app, "new")?;
    assert_eq!(app.message, "Added to All — no priority");
    assert_eq!(titles(&app), ["urgent"]);
    keys(&mut app, &[KeyCode::Down, KeyCode::Down])?;
    assert_eq!(titles(&app), ["minor"]);
    app.handle_key(KeyCode::Down)?;
    assert_eq!(app.selected_filter, 0, "Down wraps from P3 to Today");

    app.handle_key(KeyCode::Char('3'))?;
    search_actions(&mut app, "go to inbox: p2")?;
    assert_eq!(app.palette_actions().len(), 1);
    app.handle_key(KeyCode::Enter)?;
    assert_eq!(FILTERS[app.selected_filter].1, Filter::Priority(2));
    assert!(app.navigation_focused && !app.commits_focused);
    assert!(app.tasks.is_empty());
    Ok(())
}
