use anyhow::Result;
use rusqlite::{Connection, params};

use crate::generated_proto::Person;

pub fn test_sqlite() -> Result<Person> {
    let conn = Connection::open_in_memory()?;

    conn.execute(
        "CREATE TABLE person (
            id    INTEGER PRIMARY KEY,
            name  TEXT NOT NULL,
            other INTEGER
        )",
        (),
    )?;

    conn.execute(
        "INSERT INTO PERSON (id, name, other) VALUES (555, 'test', 555);",
        params![],
    )?;

    let val: Person = conn.query_one("SELECT id, name FROM person LIMIT 1", params![], |row| {
        Ok(Person {
            id: row.get(0)?,
            name: row.get(1)?
        })
    })?;
    
    Ok(val)
}
