use rusqlite::{params, Connection};

use crate::models::User;

pub fn get_user(conn: &Connection) -> Result<User, String> {
    conn.query_row(
        "SELECT id, name, avatar FROM user_info WHERE id = 'default'",
        [],
        |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar: row.get(2)?,
            })
        },
    )
    .map_err(|e| format!("Failed to get user: {}", e))
}

pub fn update_user(conn: &Connection, name: &str, avatar: Option<&str>) -> Result<(), String> {
    conn.execute(
        "UPDATE user_info SET name = ?1, avatar = ?2 WHERE id = 'default'",
        params![name, avatar],
    )
    .map_err(|e| format!("Failed to update user: {}", e))?;
    Ok(())
}
