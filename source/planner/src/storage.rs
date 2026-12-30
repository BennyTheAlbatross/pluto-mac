use crate::model::{Goal, Note, Task, valid_deadline};
use rusqlite::{Connection, Result, TransactionBehavior, params};
use std::{path::Path, time::Duration};

pub struct Store(Connection);

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(3))?;
        db.execute_batch("PRAGMA foreign_keys=ON;")?;
        Self::migrate(&mut db)?;
        Ok(Self(db))
    }

    fn migrate(db: &mut Connection) -> Result<()> {
        let version =
            |db: &Connection| db.query_row("PRAGMA user_version", [], |row| row.get::<_, u32>(0));
        if version(db)? >= 3 {
            return Ok(());
        }

        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = version(&tx)?;
        if current == 0 {
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS goals (
                    id INTEGER PRIMARY KEY, title TEXT NOT NULL, category TEXT NOT NULL DEFAULT '',
                    deadline TEXT
                 );
                 CREATE TABLE checklist (
                    id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0,
                    position INTEGER NOT NULL, goal_id INTEGER REFERENCES goals(id) ON DELETE SET NULL
                 );
                 CREATE INDEX checklist_order ON checklist(position, id);
                 CREATE TABLE planner_notes (
                    id INTEGER PRIMARY KEY CHECK(id=1), body TEXT NOT NULL
                 );",
            )?;
            let legacy_table = |name: &str| {
                tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",
                    [name],
                    |row| row.get::<_, bool>(0),
                )
            };
            if legacy_table("tasks")? {
                tx.execute_batch(
                    "INSERT INTO checklist(id,title,done,position,goal_id)
                     SELECT id,title,done,ROW_NUMBER() OVER (ORDER BY day,position,id),goal_id
                     FROM tasks;",
                )?;
            }
            if legacy_table("notes")? {
                tx.execute_batch(
                    "INSERT INTO planner_notes(id,body)
                     SELECT 1,COALESCE(GROUP_CONCAT(body,CHAR(10)||CHAR(10)),'')
                     FROM (SELECT body FROM notes WHERE body<>'' ORDER BY day);",
                )?;
            }
        }
        if current < 2 {
            tx.execute_batch(
                "ALTER TABLE checklist ADD COLUMN deferred INTEGER NOT NULL DEFAULT 0;",
            )?;
        }
        if current < 3 {
            tx.execute_batch(
                "CREATE TABLE note_tabs (
                    id INTEGER PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL DEFAULT ''
                 );
                 INSERT INTO note_tabs(id,title,body)
                 VALUES(1,'General',COALESCE((SELECT body FROM planner_notes WHERE id=1),''));
                 PRAGMA user_version=3;",
            )?;
        }
        tx.commit()
    }

    pub fn version(&self) -> Result<i64> {
        self.0
            .query_row("PRAGMA data_version", [], |row| row.get(0))
    }

    pub fn counts(&self) -> Result<(u32, u32)> {
        self.0.query_row(
            "SELECT COALESCE(SUM(done), 0), COUNT(*) FROM checklist WHERE deferred=0",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    }

    pub fn tasks(&self) -> Result<Vec<Task>> {
        self.0
            .prepare("SELECT id,title,done,goal_id,deferred FROM checklist ORDER BY position,id")?
            .query_map([], |row| {
                Ok(Task {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    done: row.get(2)?,
                    goal_id: row.get(3)?,
                    deferred: row.get(4)?,
                })
            })?
            .collect()
    }

    pub fn add_task(&self, title: &str) -> Result<()> {
        self.0.execute(
            "INSERT INTO checklist(title,position)
             SELECT ?1,COALESCE(MAX(position),0)+1 FROM checklist",
            [title.trim()],
        )?;
        Ok(())
    }

    pub fn save_task(&self, task: &Task) -> Result<()> {
        self.0.execute(
            "UPDATE checklist SET title=COALESCE(NULLIF(TRIM(?2),''),title),done=?3,goal_id=?4 WHERE id=?1",
            params![task.id, task.title, task.done, task.goal_id],
        )?;
        Ok(())
    }

    pub fn delete_task(&self, id: i64) -> Result<()> {
        self.0.execute("DELETE FROM checklist WHERE id=?1", [id])?;
        Ok(())
    }

    pub fn set_task_deferred(&self, id: i64, deferred: bool) -> Result<()> {
        self.0.execute(
            "UPDATE checklist SET deferred=?2 WHERE id=?1",
            params![id, deferred],
        )?;
        Ok(())
    }

    pub fn swap_tasks(&mut self, first: i64, second: i64) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let position = |id| {
            tx.query_row("SELECT position FROM checklist WHERE id=?1", [id], |row| {
                row.get::<_, i64>(0)
            })
        };
        let (first_position, second_position) = (position(first)?, position(second)?);
        tx.execute(
            "UPDATE checklist SET position=?2 WHERE id=?1",
            params![first, second_position],
        )?;
        tx.execute(
            "UPDATE checklist SET position=?2 WHERE id=?1",
            params![second, first_position],
        )?;
        tx.commit()
    }

    pub fn notes(&self) -> Result<Vec<Note>> {
        self.0
            .prepare("SELECT id,title,body FROM note_tabs ORDER BY id")?
            .query_map([], |row| {
                Ok(Note {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    body: row.get(2)?,
                })
            })?
            .collect()
    }

    pub fn add_note(&self, title: &str) -> Result<Note> {
        let title = title.trim();
        let id = self.0.query_row(
            "INSERT INTO note_tabs(title) VALUES(?1) RETURNING id",
            [title],
            |row| row.get(0),
        )?;
        Ok(Note {
            id,
            title: title.into(),
            body: String::new(),
        })
    }

    pub fn save_note(&self, note: &Note) -> Result<()> {
        self.0.execute(
            "UPDATE note_tabs SET body=?2 WHERE id=?1",
            params![note.id, note.body],
        )?;
        Ok(())
    }

    pub fn goals(&self) -> Result<Vec<Goal>> {
        self.0.prepare("SELECT id,title,category,COALESCE(deadline,'') FROM goals ORDER BY category COLLATE NOCASE,id")?
            .query_map([], |row| Ok(Goal {
                id: row.get(0)?, title: row.get(1)?, category: row.get(2)?,
                deadline: row.get(3)?,
            }))?.collect()
    }

    pub fn add_goal(&self, title: &str) -> Result<()> {
        self.0
            .execute("INSERT INTO goals(title) VALUES(?1)", [title.trim()])?;
        Ok(())
    }

    pub fn save_goal(&self, goal: &Goal) -> Result<()> {
        self.0.execute(
            "UPDATE goals SET title=COALESCE(NULLIF(TRIM(?2),''),title),category=?3,
             deadline=CASE WHEN ?4 IS NULL THEN deadline ELSE NULLIF(?4,'') END WHERE id=?1",
            params![
                goal.id,
                goal.title,
                goal.category,
                valid_deadline(&goal.deadline).then_some(&goal.deadline),
            ],
        )?;
        Ok(())
    }

    pub fn delete_goal(&self, id: i64) -> Result<()> {
        self.0.execute("DELETE FROM goals WHERE id=?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_flattens_existing_days_once_and_keeps_notes_and_goal_links() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.execute_batch(
            "PRAGMA foreign_keys=ON;
             CREATE TABLE goals(id INTEGER PRIMARY KEY, title TEXT, category TEXT, deadline TEXT, progress INTEGER);
             CREATE TABLE tasks(id INTEGER PRIMARY KEY, day TEXT, title TEXT, done INTEGER, position INTEGER, goal_id INTEGER);
             CREATE TABLE notes(day TEXT PRIMARY KEY, body TEXT);
             INSERT INTO goals VALUES(1,'Learn Rust','Learning',NULL,50);
             INSERT INTO tasks VALUES(11,'2026-11-24','Second',1,1,1),(12,'2026-11-23','First',0,1,NULL);
             INSERT INTO notes VALUES('2026-11-24','After'),('2026-11-23','Before');",
        )?;
        Store::migrate(&mut db)?;
        Store::migrate(&mut db)?;
        let store = Store(db);
        assert_eq!(store.counts()?, (1, 2));
        let tasks = store.tasks()?;
        assert_eq!(tasks[0].title, "First");
        assert_eq!(tasks[1].goal_id, Some(1));
        assert_eq!(store.notes()?[0].body, "Before\n\nAfter");
        store.delete_goal(1)?;
        assert_eq!(store.tasks()?[1].goal_id, None);
        store.add_task("Third")?;
        assert_eq!(store.counts()?, (1, 3));
        Ok(())
    }

    #[test]
    fn version_one_tasks_stay_active_and_can_be_deferred_and_restored() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.execute_batch(
            "CREATE TABLE checklist (
                id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0,
                position INTEGER NOT NULL, goal_id INTEGER
             );
             CREATE TABLE planner_notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL);
             INSERT INTO checklist VALUES (3,'Linked task',1,1,7),(4,'Other task',0,2,NULL);
             PRAGMA user_version=1;",
        )?;
        Store::migrate(&mut db)?;
        Store::migrate(&mut db)?;
        let store = Store(db);
        assert!(store.tasks()?.iter().all(|task| !task.deferred));
        assert_eq!(store.counts()?, (1, 2));
        store.set_task_deferred(3, true)?;
        assert_eq!(store.counts()?, (0, 1));
        store.add_task("New task")?;
        let tasks = store.tasks()?;
        assert!(tasks[0].deferred);
        assert!(!tasks[2].deferred);

        store.set_task_deferred(3, false)?;
        let restored = &store.tasks()?[0];
        assert_eq!(restored.id, 3);
        assert_eq!(restored.title, "Linked task");
        assert_eq!(restored.goal_id, Some(7));
        assert!(restored.done);
        assert!(!restored.deferred);
        assert_eq!(store.counts()?, (1, 3));
        Ok(())
    }

    #[test]
    fn notes_migrate_to_general_and_tab_bodies_save_independently() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.execute_batch(
            "CREATE TABLE checklist (id INTEGER PRIMARY KEY);
             CREATE TABLE planner_notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL);
             INSERT INTO planner_notes VALUES (1,'Existing notes');
             PRAGMA user_version=2;",
        )?;
        Store::migrate(&mut db)?;
        let store = Store(db);
        let general = &store.notes()?[0];
        assert_eq!(general.title, "General");
        assert_eq!(general.body, "Existing notes");

        let mut work = store.add_note(" Work ")?;
        assert_eq!(work.title, "Work");
        assert!(work.body.is_empty());
        work.body = "Plan\nChecklist".into();
        store.save_note(&work)?;
        let ideas = store.add_note("Ideas")?;

        let Store(mut db) = store;
        Store::migrate(&mut db)?;
        let notes = Store(db).notes()?;
        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].body, "Existing notes");
        assert_eq!(notes[1].id, work.id);
        assert_eq!(notes[1].body, "Plan\nChecklist");
        assert_eq!(notes[2].id, ideas.id);
        assert!(notes[2].body.is_empty());
        Ok(())
    }

    #[test]
    fn former_subtasks_are_listed_and_moved_independently() -> Result<()> {
        let store = Store::open(Path::new(":memory:"))?;
        store.0.execute_batch(
            "ALTER TABLE checklist ADD COLUMN parent_id INTEGER REFERENCES checklist(id) ON DELETE SET NULL;
             INSERT INTO checklist(id,title,position) VALUES(1,'Parent',1);
             INSERT INTO checklist(id,title,position,parent_id) VALUES(2,'Former subtask',2,1);
             PRAGMA user_version=4;",
        )?;
        let Store(mut db) = store;
        Store::migrate(&mut db)?;
        let store = Store(db);
        assert_eq!(store.tasks()?.len(), 2);
        store.set_task_deferred(1, true)?;
        assert_eq!(store.counts()?, (0, 1));
        assert_eq!(store.tasks()?[1].title, "Former subtask");
        assert!(!store.tasks()?[1].deferred);
        Ok(())
    }

    #[test]
    fn partial_deadline_does_not_overwrite_saved_date_or_drop_other_edits() -> Result<()> {
        let store = Store::open(Path::new(":memory:"))?;
        store.add_goal("Learn Rust")?;
        let mut goal = store.goals()?.remove(0);
        goal.deadline = "2026-12-01".into();
        store.save_goal(&goal)?;
        goal.deadline = "2026-12-".into();
        goal.category = "Learning".into();
        store.save_goal(&goal)?;
        let saved = store.goals()?.remove(0);
        assert_eq!(saved.deadline, "2026-12-01");
        assert_eq!(saved.category, "Learning");
        goal.deadline.clear();
        store.save_goal(&goal)?;
        assert!(store.goals()?[0].deadline.is_empty());
        Ok(())
    }
}
