//! Environments and Categories as real rows with ids (format v3).
//!
//! An Environment is a top-level board scope; a Category is a folder inside
//! exactly one Environment. Names are v2 ciphertexts bound to their row
//! (`environment:<id>` / `category:<id>`, field `name`), so the database shows
//! no names. Lookups by name decrypt the (small) tables and compare in memory.
//!
//! Items are placed by name: [`Store::place`] finds the Environment and the
//! Category in it by exact name, creating either in the caller's transaction.
//! Rename and delete (with reassignment) run in one transaction each.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::appearance::{self, OwnerKind};
use crate::crypto::field;
use crate::failpoint;
use crate::fsutil::now_ms;
use crate::seal::{owner, Sealer};
use crate::store::{sql, Store};

/// Where a deleted Category's Items go, inside the same Environment.
pub const UNCATEGORIZED: &str = "Uncategorized";

pub(crate) const ENV_TABLE: &str = "environment";
pub(crate) const CAT_TABLE: &str = "category";

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Environment {
    pub id: String,
    pub name: String,
    /// Sidebar order, ascending.
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub environment_id: String,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
}

fn clean(name: &str) -> String {
    name.trim().to_string()
}

pub(crate) fn insert_env(
    s: &Sealer,
    conn: &Connection,
    id: &str,
    name: &str,
    position: i64,
    now: i64,
) -> Result<(), String> {
    let ct = s.seal_str(&owner(ENV_TABLE, id), field::NAME, name)?;
    conn.execute(
        "INSERT INTO environments (id, name, position, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id, ct, position, now],
    )
    .map_err(sql)?;
    Ok(())
}

pub(crate) fn insert_category(
    s: &Sealer,
    conn: &Connection,
    id: &str,
    environment_id: &str,
    name: &str,
    now: i64,
) -> Result<(), String> {
    let ct = s.seal_str(&owner(CAT_TABLE, id), field::NAME, name)?;
    conn.execute(
        "INSERT INTO categories (id, environment_id, name, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id, environment_id, ct, now],
    )
    .map_err(sql)?;
    Ok(())
}

impl Store {
    /// Every Environment, in sidebar order.
    pub(crate) fn environments(&self, conn: &Connection) -> Result<Vec<Environment>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, position, created_at, updated_at FROM environments \
                 ORDER BY position, created_at, id",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Vec<u8>>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, ct, position, created_at, updated_at) = row.map_err(sql)?;
            let name = self.s.open_str(&owner(ENV_TABLE, &id), field::NAME, &ct)?;
            out.push(Environment {
                id,
                name,
                position,
                created_at,
                updated_at,
            });
        }
        Ok(out)
    }

    /// Every Category, by Environment order, then name.
    pub(crate) fn categories(&self, conn: &Connection) -> Result<Vec<Category>, String> {
        let order: Vec<String> = self.environments(conn)?.into_iter().map(|e| e.id).collect();
        let mut stmt = conn
            .prepare("SELECT id, environment_id, name, created_at, updated_at FROM categories")
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, environment_id, ct, created_at, updated_at) = row.map_err(sql)?;
            let name = self.s.open_str(&owner(CAT_TABLE, &id), field::NAME, &ct)?;
            out.push(Category {
                id,
                environment_id,
                name,
                created_at,
                updated_at,
            });
        }
        let pos = |env: &str| order.iter().position(|e| e == env).unwrap_or(usize::MAX);
        out.sort_by(|a, b| {
            pos(&a.environment_id)
                .cmp(&pos(&b.environment_id))
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(out)
    }

    fn environment(&self, conn: &Connection, id: &str) -> Result<Environment, String> {
        self.environments(conn)?
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("environment {id} not found"))
    }

    fn category(&self, conn: &Connection, id: &str) -> Result<Category, String> {
        let row: Option<(String, Vec<u8>, i64, i64)> = conn
            .query_row(
                "SELECT environment_id, name, created_at, updated_at FROM categories WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(sql)?;
        let (environment_id, ct, created_at, updated_at) =
            row.ok_or_else(|| format!("category {id} not found"))?;
        Ok(Category {
            id: id.to_string(),
            environment_id,
            name: self.s.open_str(&owner(CAT_TABLE, id), field::NAME, &ct)?,
            created_at,
            updated_at,
        })
    }

    pub(crate) fn category_name(&self, conn: &Connection, id: &str) -> Result<String, String> {
        Ok(self.category(conn, id)?.name)
    }

    pub(crate) fn find_env(&self, conn: &Connection, name: &str) -> Result<Option<String>, String> {
        Ok(self
            .environments(conn)?
            .into_iter()
            .find(|e| e.name == name)
            .map(|e| e.id))
    }

    fn find_category(
        &self,
        conn: &Connection,
        environment_id: &str,
        name: &str,
    ) -> Result<Option<String>, String> {
        Ok(self
            .categories(conn)?
            .into_iter()
            .find(|c| c.environment_id == environment_id && c.name == name)
            .map(|c| c.id))
    }

    fn next_env_position(&self, conn: &Connection) -> Result<i64, String> {
        conn.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM environments",
            [],
            |r| r.get(0),
        )
        .map_err(sql)
    }

    /// The Environment named exactly `name`, created at the end if missing.
    pub(crate) fn ensure_env(&self, conn: &Connection, name: &str) -> Result<String, String> {
        let name = clean(name);
        if name.is_empty() {
            return Err("an Environment needs a name".into());
        }
        if let Some(id) = self.find_env(conn, &name)? {
            return Ok(id);
        }
        let id = uuid::Uuid::new_v4().to_string();
        insert_env(
            &self.s,
            conn,
            &id,
            &name,
            self.next_env_position(conn)?,
            now_ms(),
        )?;
        Ok(id)
    }

    /// The Category named exactly `name` in `environment_id`, created if
    /// missing. An empty name means [`UNCATEGORIZED`].
    pub(crate) fn ensure_category(
        &self,
        conn: &Connection,
        environment_id: &str,
        name: &str,
    ) -> Result<String, String> {
        let mut name = clean(name);
        if name.is_empty() {
            name = UNCATEGORIZED.to_string();
        }
        if let Some(id) = self.find_category(conn, environment_id, &name)? {
            return Ok(id);
        }
        let id = uuid::Uuid::new_v4().to_string();
        insert_category(&self.s, conn, &id, environment_id, &name, now_ms())?;
        Ok(id)
    }

    /// Resolve an Item's placement by names: `(environment id, category id)`.
    pub(crate) fn place(
        &self,
        conn: &Connection,
        environment: &str,
        category: &str,
    ) -> Result<(String, String), String> {
        let env = self.ensure_env(conn, environment)?;
        let cat = self.ensure_category(conn, &env, category)?;
        Ok((env, cat))
    }

    fn env_name_taken(
        &self,
        conn: &Connection,
        name: &str,
        except: Option<&str>,
    ) -> Result<bool, String> {
        let lower = name.to_lowercase();
        Ok(self
            .environments(conn)?
            .iter()
            .any(|e| Some(e.id.as_str()) != except && e.name.to_lowercase() == lower))
    }

    /// A new, empty Environment at the end of the list. Names are unique,
    /// ignoring case.
    pub(crate) fn create_environment(&self, name: &str) -> Result<String, String> {
        let name = clean(name);
        if name.is_empty() {
            return Err("an Environment needs a name".into());
        }
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        if self.env_name_taken(&tx, &name, None)? {
            return Err(format!("An environment named “{name}” already exists."));
        }
        let id = uuid::Uuid::new_v4().to_string();
        insert_env(
            &self.s,
            &tx,
            &id,
            &name,
            self.next_env_position(&tx)?,
            now_ms(),
        )?;
        tx.commit().map_err(sql)?;
        Ok(id)
    }

    /// Rename an Environment. Its Items, Categories and appearance stay with
    /// it (they reference the id); a default-Environment setting follows.
    pub(crate) fn rename_environment(&self, id: &str, name: &str) -> Result<(), String> {
        let name = clean(name);
        if name.is_empty() {
            return Err("an Environment needs a name".into());
        }
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let old = self.environment(&tx, id)?;
        if self.env_name_taken(&tx, &name, Some(id))? {
            return Err(format!("An environment named “{name}” already exists."));
        }
        let ct = self.s.seal_str(&owner(ENV_TABLE, id), field::NAME, &name)?;
        tx.execute(
            "UPDATE environments SET name=?1, updated_at=?2 WHERE id=?3",
            params![ct, now_ms(), id],
        )
        .map_err(sql)?;
        failpoint::hit(failpoint::TAXONOMY_MID).map_err(|e| e.to_string())?;
        crate::kv::rename_default_environment(self, &tx, &old.name, Some(&name))?;
        tx.commit().map_err(sql)
    }

    /// Delete an Environment. Its live Items move to the Environment named
    /// `reassign_to` (created if missing), each Category with them (merged
    /// into a same-named Category there). An Environment without Items just
    /// goes, with its Categories. Returns cover blobs to delete after commit.
    pub(crate) fn delete_environment(
        &self,
        id: &str,
        reassign_to: &str,
    ) -> Result<Vec<String>, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let env = self.environment(&tx, id)?;
        let live: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM items WHERE environment_id=?1 AND deleted_at IS NULL",
                [id],
                |r| r.get(0),
            )
            .map_err(sql)?;
        let cats: Vec<Category> = self
            .categories(&tx)?
            .into_iter()
            .filter(|c| c.environment_id == id)
            .collect();
        let mut gone = Vec::new();
        if live > 0 {
            if clean(reassign_to) == env.name {
                return Err("an Environment can't be reassigned to itself".into());
            }
            let target = self.ensure_env(&tx, reassign_to)?;
            for c in &cats {
                match self.find_category(&tx, &target, &c.name)? {
                    Some(t) => {
                        move_items(&tx, &c.id, &t)?;
                        gone.extend(appearance::merge(
                            &self.s,
                            &tx,
                            OwnerKind::Category,
                            &c.id,
                            &t,
                        )?);
                        delete_category_row(&tx, &c.id)?;
                    }
                    None => {
                        tx.execute(
                            "UPDATE categories SET environment_id=?1, updated_at=?2 WHERE id=?3",
                            params![target, now_ms(), c.id],
                        )
                        .map_err(sql)?;
                    }
                }
                failpoint::hit(failpoint::TAXONOMY_MID).map_err(|e| e.to_string())?;
            }
            tx.execute(
                "UPDATE items SET environment_id=?1, updated_at=?2 \
                 WHERE environment_id=?3 AND deleted_at IS NULL",
                params![target, now_ms(), id],
            )
            .map_err(sql)?;
        } else {
            for c in &cats {
                gone.extend(appearance::drop_appearance(
                    &tx,
                    OwnerKind::Category,
                    &c.id,
                )?);
                delete_category_row(&tx, &c.id)?;
            }
        }
        gone.extend(appearance::drop_appearance(
            &tx,
            OwnerKind::Environment,
            id,
        )?);
        tx.execute("DELETE FROM environments WHERE id=?1", [id])
            .map_err(sql)?;
        crate::kv::rename_default_environment(self, &tx, &env.name, None)?;
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// Rename Categories (one folder, possibly in several Environments) in one
    /// transaction. A rename onto a name that already exists in the same
    /// Environment merges into it: Items move, the renamed folder's appearance
    /// is laid over the target's. Returns cover blobs to delete after commit.
    pub(crate) fn rename_categories(
        &self,
        ids: &[String],
        name: &str,
    ) -> Result<Vec<String>, String> {
        let name = clean(name);
        if name.is_empty() {
            return Err("a Category needs a name".into());
        }
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut gone = Vec::new();
        for id in ids {
            let c = self.category(&tx, id)?;
            if c.name == name {
                continue;
            }
            match self.find_category(&tx, &c.environment_id, &name)? {
                Some(t) => {
                    move_items(&tx, id, &t)?;
                    gone.extend(appearance::merge(
                        &self.s,
                        &tx,
                        OwnerKind::Category,
                        id,
                        &t,
                    )?);
                    delete_category_row(&tx, id)?;
                }
                None => {
                    let ct = self.s.seal_str(&owner(CAT_TABLE, id), field::NAME, &name)?;
                    tx.execute(
                        "UPDATE categories SET name=?1, updated_at=?2 WHERE id=?3",
                        params![ct, now_ms(), id],
                    )
                    .map_err(sql)?;
                }
            }
            failpoint::hit(failpoint::TAXONOMY_MID).map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// Delete Categories in one transaction. Their Items move to
    /// [`UNCATEGORIZED`] in the same Environment; their appearance goes.
    /// Returns cover blobs to delete after commit.
    pub(crate) fn delete_categories(&self, ids: &[String]) -> Result<Vec<String>, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut gone = Vec::new();
        for id in ids {
            let c = self.category(&tx, id)?;
            let target = self.ensure_category(&tx, &c.environment_id, UNCATEGORIZED)?;
            gone.extend(appearance::drop_appearance(&tx, OwnerKind::Category, id)?);
            if target != *id {
                move_items(&tx, id, &target)?;
                delete_category_row(&tx, id)?;
            }
            failpoint::hit(failpoint::TAXONOMY_MID).map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// Put Environments in this order (ids not listed keep their relative
    /// order after the listed ones).
    pub(crate) fn order_environments(
        &self,
        conn: &Connection,
        first: &[String],
    ) -> Result<(), String> {
        let all = self.environments(conn)?;
        let mut order: Vec<&str> = first
            .iter()
            .filter(|id| all.iter().any(|e| &e.id == *id))
            .map(|s| s.as_str())
            .collect();
        for e in &all {
            if !order.contains(&e.id.as_str()) {
                order.push(&e.id);
            }
        }
        for (i, id) in order.iter().enumerate() {
            conn.execute(
                "UPDATE environments SET position=?1 WHERE id=?2",
                params![i as i64, id],
            )
            .map_err(sql)?;
        }
        Ok(())
    }
}

fn move_items(conn: &Connection, from: &str, to: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE items SET category_id=?1, updated_at=?2 WHERE category_id=?3 AND deleted_at IS NULL",
        params![to, now_ms(), from],
    )
    .map_err(sql)?;
    Ok(())
}

fn delete_category_row(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM categories WHERE id=?1", [id])
        .map_err(sql)?;
    Ok(())
}
