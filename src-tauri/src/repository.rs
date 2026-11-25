use std::sync::{Mutex};
use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::{Board, Counts, Filter, Task};

pub trait TaskRepository: Send + Sync {
    fn board(&self, filter: Filter) -> Result<Board, AppError>;
    fn create(&self, title: &str) -> Result<i64, AppError>;
    fn set_completed(&self, id:i64, completed: bool) -> Result<(), AppError>;    
    fn delete(&self, id: i64)-> Result<(), AppError>;
}

pub struct SqliteTasks{
    conn: Mutex<Connection>,
}

impl SqliteTasks{
    pub fn new(conn: Connection)-> Self {
        Self {conn: Mutex::new(conn)}
    }

    fn conn(&self)-> Result<std::sync::MutexGuard<'_,Connection>,AppError>{
        self.conn.lock().map_err(|_| AppError::Lock)
    }
}

impl TaskRepository for SqliteTasks{
    fn board(&self, filter:  Filter)-> Result<Board,AppError>{
        let conn = self.conn()?;

        let (where_clause, order)= match filter {
            Filter::All =>("","completed ASC, datetime(created_at) DESC, id DESC"),
            Filter::Active =>("WHERE completed = 0","datetime(created_at) DESC, id DESC"),
            Filter::Completed =>("WHERE completed = 1","datetime(created_at) DESC, id DESC"),
        };

        let sql = format!(
            "SELECT id, title, completed, created_at, updated_at
             FROM tasks {where_clause} ORDER BY {order}"
        );

        let mut stmt = conn.prepare(&sql)?;
        let tasks =stmt
        .query_map([], |row|{
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                completed: row.get::<_, i64>(2)? !=0,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,

            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(Board {tasks, counts: counts(&conn)?})
    }

    fn create(&self, title: &str) -> Result<i64, AppError> {
        let title = title.trim();
        if title.is_empty(){ return Err(AppError::EmptyTitle);}

        let conn = self.conn()?;
        conn.execute("INSERT INTO tasks(title) VALUES(?1)",
        params![title])?;
        Ok(conn.last_insert_rowid())
    }

    fn set_completed(&self, id: i64, completed: bool)-> Result<(), AppError> {
        let conn = self.conn()?;

        
        let affected =conn.execute(
            "UPDATE tasks SET completed= ?1,
            updated_at=datetime('now') WHERE id =?2",
            params![completed as i64, id]
        )?;

        if affected == 0{
            return Err(AppError::NotFound);
        }

        Ok(())
    }

    fn delete(&self, id: i64)-> Result<(),AppError> {
        let conn = self.conn()?;
        let affected = conn.execute(
            "DELETE FROM tasks WHERE id =?1",
            params![id]
        )?;

        if affected == 0 {
            return Err(AppError::NotFound)
        }

        Ok(())
    }
}

fn counts(conn: &Connection)-> Result<Counts,AppError>{
    let counts = conn.query_row(
        "SELECT COUNT(*),
            COALESCE(SUM(completed = 0), 0),
            COALESCE(SUM(completed = 1), 0)
        FROM tasks",
        [],
        |row|{
            Ok(Counts{
                total: row.get(0)?,
                pending: row.get(1)?,
                completed: row.get(2)?,
            })
        },
    )?;
    Ok(counts)
}

#[cfg(test)]
mod tests {
        use super::*;

        fn repo() -> SqliteTasks{
            SqliteTasks::new(crate::db::open_in_memory().unwrap())
        }



    #[test]
    fn crea_y_recorta_titulo(){
        let r = repo();
        r.create("  Comprar el pan  ").unwrap();
        let b = r.board(Filter::All).unwrap();
        assert_eq!(b.tasks.len(),1);
        assert_eq!(b.tasks[0].title,"Comprar el pan");
        assert_eq!((b.counts.total, b.counts.pending), (1,1));
    }

    #[test]
    fn filtra_y_cuenta(){
        let r = repo();
        let a = r.create("a").unwrap();
        r.create("b").unwrap();
        r.set_completed(a, true).unwrap();

        assert_eq!(r.board(Filter::Active).unwrap().tasks.len(), 1);
        assert_eq!(r.board(Filter::Completed).unwrap().tasks.len(), 1);

        let c = r.board(Filter::All).unwrap().counts;
        assert_eq!((c.total, c.pending, c.completed), (2, 1, 1));
    }

    #[test]
    fn errores_de_contrato() {
        let r = repo();
        assert!(matches!(r.create("   "), Err(AppError::EmptyTitle)));
        assert!(matches!(r.set_completed(999, true), Err(AppError::NotFound)));
        assert!(matches!(r.delete(999), Err(AppError::NotFound)));

        let id = r.create("x").unwrap();
        r.delete(id).unwrap();
        assert!(r.board(Filter::All).unwrap().tasks.is_empty());
    }
}