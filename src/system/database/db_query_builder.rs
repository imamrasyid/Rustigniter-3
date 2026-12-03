use std::collections::HashMap;
use std::fmt::{Display, Formatter};

#[derive(Clone, Debug, PartialEq)]
pub enum CiValue {
    Null,
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Text(String),
}

impl Display for CiValue {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Null => formatter.write_str("NULL"),
            Self::Integer(value) => value.fmt(formatter),
            Self::Float(value) => value.fmt(formatter),
            Self::Boolean(value) => value.fmt(formatter),
            Self::Text(value) => write!(formatter, "'{value}'"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CiQuery {
    pub sql: String,
    pub bindings: Vec<CiValue>,
}

pub type CiRow = HashMap<String, CiValue>;

#[derive(Clone, Debug, Default)]
pub struct CiQueryBuilder {
    table: Option<String>,
    columns: Vec<String>,
    distinct: bool,
    predicates: Vec<String>,
    bindings: Vec<CiValue>,
    order_by: Vec<(String, bool)>,
    group_by: Vec<String>,
    having: Vec<(String, CiValue)>,
    joins: Vec<(String, String, String)>,
    limit: Option<u64>,
    offset: Option<u64>,
}

impl CiQueryBuilder {
    pub fn select(columns: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    pub fn distinct(mut self) -> Self {
        self.distinct = true;
        self
    }

    pub fn from(mut self, table: impl Into<String>) -> Self {
        self.table = Some(table.into());
        self
    }

    pub fn where_eq(mut self, column: impl Into<String>, value: CiValue) -> Self {
        self.predicates.push(format!("{} = ?", column.into()));
        self.bindings.push(value);
        self
    }

    pub fn where_not(mut self, column: impl Into<String>, value: CiValue) -> Self {
        self.predicates.push(format!("{} <> ?", column.into()));
        self.bindings.push(value);
        self
    }

    pub fn where_null(mut self, column: impl Into<String>) -> Self {
        self.predicates.push(format!("{} IS NULL", column.into()));
        self
    }

    pub fn where_not_null(mut self, column: impl Into<String>) -> Self {
        self.predicates
            .push(format!("{} IS NOT NULL", column.into()));
        self
    }

    pub fn or_where_eq(mut self, column: impl Into<String>, value: CiValue) -> Self {
        if let Some(predicate) = self.predicates.last_mut() {
            *predicate = format!("({predicate} OR {} = ?)", column.into());
        } else {
            self.predicates.push(format!("{} = ?", column.into()));
        }
        self.bindings.push(value);
        self
    }

    pub fn where_in(
        mut self,
        column: impl Into<String>,
        values: impl IntoIterator<Item = CiValue>,
    ) -> Self {
        let values = values.into_iter().collect::<Vec<_>>();
        if !values.is_empty() {
            let placeholders = std::iter::repeat_n("?", values.len())
                .collect::<Vec<_>>()
                .join(", ");
            self.predicates
                .push(format!("{} IN ({placeholders})", column.into()));
            self.bindings.extend(values);
        } else {
            self.predicates.push("1 = 0".into());
        }
        self
    }

    pub fn where_not_in(
        mut self,
        column: impl Into<String>,
        values: impl IntoIterator<Item = CiValue>,
    ) -> Self {
        let values = values.into_iter().collect::<Vec<_>>();
        if values.is_empty() {
            return self;
        }
        let placeholders = std::iter::repeat_n("?", values.len())
            .collect::<Vec<_>>()
            .join(", ");
        self.predicates
            .push(format!("{} NOT IN ({placeholders})", column.into()));
        self.bindings.extend(values);
        self
    }

    pub fn like(mut self, column: impl Into<String>, value: impl Into<String>) -> Self {
        self.predicates.push(format!("{} LIKE ?", column.into()));
        self.bindings.push(CiValue::Text(value.into()));
        self
    }

    pub fn order_by(mut self, column: impl Into<String>, descending: bool) -> Self {
        self.order_by.push((column.into(), descending));
        self
    }

    pub fn group_by(mut self, column: impl Into<String>) -> Self {
        self.group_by.push(column.into());
        self
    }

    pub fn having_eq(mut self, expression: impl Into<String>, value: CiValue) -> Self {
        self.having.push((expression.into(), value));
        self
    }

    pub fn join(
        mut self,
        table: impl Into<String>,
        condition: impl Into<String>,
        join_type: impl Into<String>,
    ) -> Self {
        self.joins
            .push((join_type.into(), table.into(), condition.into()));
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn build(self) -> Result<CiQuery, String> {
        let table = self
            .table
            .ok_or_else(|| "Database table is required".to_owned())?;
        let columns = if self.columns.is_empty() {
            "*".to_owned()
        } else {
            self.columns.join(", ")
        };
        let mut sql = format!(
            "SELECT {}{columns} FROM {table}",
            if self.distinct { "DISTINCT " } else { "" }
        );
        let bindings = self.bindings;

        for (join_type, join_table, condition) in &self.joins {
            sql.push_str(&format!(
                " {} JOIN {} ON {}",
                join_type.to_ascii_uppercase(),
                join_table,
                condition
            ));
        }

        if !self.predicates.is_empty() {
            let predicates = self.predicates.join(" AND ");
            sql.push_str(" WHERE ");
            sql.push_str(&predicates);
        }
        if !self.group_by.is_empty() {
            sql.push_str(" GROUP BY ");
            sql.push_str(&self.group_by.join(", "));
        }
        if !self.having.is_empty() {
            sql.push_str(" HAVING ");
            sql.push_str(
                &self
                    .having
                    .iter()
                    .map(|(expression, _)| format!("{expression} = ?"))
                    .collect::<Vec<_>>()
                    .join(" AND "),
            );
        }
        let mut bindings = bindings;
        bindings.extend(self.having.into_iter().map(|(_, value)| value));
        if !self.order_by.is_empty() {
            sql.push_str(" ORDER BY ");
            sql.push_str(
                &self
                    .order_by
                    .iter()
                    .map(|(column, descending)| {
                        format!("{column}{}", if *descending { " DESC" } else { " ASC" })
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        if let Some(limit) = self.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }
        if let Some(offset) = self.offset {
            sql.push_str(&format!(" OFFSET {offset}"));
        }

        Ok(CiQuery { sql, bindings })
    }

    pub fn insert(
        table: impl Into<String>,
        fields: &[(String, CiValue)],
    ) -> Result<CiQuery, String> {
        if fields.is_empty() {
            return Err("Insert requires at least one field".into());
        }
        let columns = fields
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let placeholders = std::iter::repeat_n("?", fields.len())
            .collect::<Vec<_>>()
            .join(", ");
        Ok(CiQuery {
            sql: format!(
                "INSERT INTO {} ({columns}) VALUES ({placeholders})",
                table.into()
            ),
            bindings: fields.iter().map(|(_, value)| value.clone()).collect(),
        })
    }

    pub fn update(
        table: impl Into<String>,
        fields: &[(String, CiValue)],
        key: &str,
        key_value: CiValue,
    ) -> Result<CiQuery, String> {
        if fields.is_empty() {
            return Err("Update requires at least one field".into());
        }
        let assignments = fields
            .iter()
            .map(|(name, _)| format!("{name} = ?"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut bindings = fields
            .iter()
            .map(|(_, value)| value.clone())
            .collect::<Vec<_>>();
        bindings.push(key_value);
        Ok(CiQuery {
            sql: format!("UPDATE {} SET {assignments} WHERE {key} = ?", table.into()),
            bindings,
        })
    }

    pub fn delete(table: impl Into<String>, key: &str, key_value: CiValue) -> CiQuery {
        CiQuery {
            sql: format!("DELETE FROM {} WHERE {key} = ?", table.into()),
            bindings: vec![key_value],
        }
    }
}

pub trait CiDatabase: Send + Sync {
    fn query(&self, query: CiQuery) -> Result<Vec<Vec<CiValue>>, String>;

    fn query_rows(&self, _query: CiQuery) -> Result<Vec<CiRow>, String> {
        Err("Named rows are not supported by this database driver".into())
    }

    fn execute(&self, query: CiQuery) -> Result<u64, String>;

    fn begin(&self) -> Result<(), String> {
        Err("Transactions are not supported by this database driver".into())
    }

    fn commit(&self) -> Result<(), String> {
        Err("Transactions are not supported by this database driver".into())
    }

    fn rollback(&self) -> Result<(), String> {
        Err("Transactions are not supported by this database driver".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_parameterized_select_query() {
        let query = CiQueryBuilder::select(["id", "name"])
            .from("users")
            .where_eq("active", CiValue::Boolean(true))
            .where_eq("role", CiValue::Text("admin".into()))
            .order_by("id", true)
            .limit(10)
            .offset(20)
            .build()
            .unwrap();

        assert_eq!(
            query.sql,
            "SELECT id, name FROM users WHERE active = ? AND role = ? ORDER BY id DESC LIMIT 10 OFFSET 20"
        );
        assert_eq!(query.bindings.len(), 2);
    }

    #[test]
    fn builds_in_and_like_predicates_with_bindings() {
        let query = CiQueryBuilder::select(["id"])
            .from("users")
            .where_in("id", [CiValue::Integer(1), CiValue::Integer(2)])
            .like("name", "%rust%")
            .build()
            .unwrap();
        assert_eq!(
            query.sql,
            "SELECT id FROM users WHERE id IN (?, ?) AND name LIKE ?"
        );
        assert_eq!(query.bindings.len(), 3);
    }

    #[test]
    fn builds_not_and_or_predicates() {
        let query = CiQueryBuilder::select(["id"])
            .from("users")
            .where_not("status", CiValue::Text("deleted".into()))
            .or_where_eq("role", CiValue::Text("admin".into()))
            .build()
            .unwrap();
        assert_eq!(
            query.sql,
            "SELECT id FROM users WHERE (status <> ? OR role = ?)"
        );
        assert_eq!(query.bindings.len(), 2);
    }

    #[test]
    fn builds_null_predicates_without_bindings() {
        let query = CiQueryBuilder::select(["id"])
            .from("users")
            .where_null("deleted_at")
            .where_not_null("email")
            .build()
            .unwrap();
        assert_eq!(
            query.sql,
            "SELECT id FROM users WHERE deleted_at IS NULL AND email IS NOT NULL"
        );
        assert!(query.bindings.is_empty());
    }

    #[test]
    fn builds_group_and_having_before_ordering() {
        let query = CiQueryBuilder::select(["role", "COUNT(*)"])
            .from("users")
            .group_by("role")
            .having_eq("COUNT(*)", CiValue::Integer(2))
            .order_by("role", false)
            .build()
            .unwrap();
        assert_eq!(
            query.sql,
            "SELECT role, COUNT(*) FROM users GROUP BY role HAVING COUNT(*) = ? ORDER BY role ASC"
        );
        assert_eq!(query.bindings, vec![CiValue::Integer(2)]);
    }

    #[test]
    fn builds_joined_query() {
        let query = CiQueryBuilder::select(["users.id", "profiles.name"])
            .from("users")
            .join("profiles", "profiles.user_id = users.id", "left")
            .build()
            .unwrap();
        assert_eq!(
            query.sql,
            "SELECT users.id, profiles.name FROM users LEFT JOIN profiles ON profiles.user_id = users.id"
        );
    }

    #[test]
    fn builds_distinct_select() {
        let query = CiQueryBuilder::select(["role"])
            .distinct()
            .from("users")
            .build()
            .unwrap();
        assert_eq!(query.sql, "SELECT DISTINCT role FROM users");
    }

    #[test]
    fn preserves_multiple_order_by_clauses() {
        let query = CiQueryBuilder::select(["id"])
            .from("users")
            .order_by("active", true)
            .order_by("name", false)
            .build()
            .unwrap();
        assert_eq!(
            query.sql,
            "SELECT id FROM users ORDER BY active DESC, name ASC"
        );
    }

    #[test]
    fn empty_in_list_cannot_match_every_row() {
        let query = CiQueryBuilder::select(["id"])
            .from("users")
            .where_in("id", std::iter::empty())
            .build()
            .unwrap();
        assert_eq!(query.sql, "SELECT id FROM users WHERE 1 = 0");
        assert!(query.bindings.is_empty());
    }

    #[test]
    fn builds_not_in_predicate_and_empty_list_is_neutral() {
        let query = CiQueryBuilder::select(["id"])
            .from("users")
            .where_not_in("id", [CiValue::Integer(1), CiValue::Integer(2)])
            .build()
            .unwrap();
        assert_eq!(query.sql, "SELECT id FROM users WHERE id NOT IN (?, ?)");
        assert_eq!(query.bindings.len(), 2);

        let neutral = CiQueryBuilder::select(["id"])
            .from("users")
            .where_not_in("id", std::iter::empty())
            .build()
            .unwrap();
        assert_eq!(neutral.sql, "SELECT id FROM users");
    }

    #[test]
    fn rejects_query_without_table() {
        let error = CiQueryBuilder::select(["*"]).build().unwrap_err();
        assert_eq!(error, "Database table is required");
    }

    #[test]
    fn builds_write_queries_with_bindings() {
        let fields = vec![("name".into(), CiValue::Text("Rust".into()))];
        assert_eq!(
            CiQueryBuilder::insert("users", &fields).unwrap().sql,
            "INSERT INTO users (name) VALUES (?)"
        );
        assert_eq!(
            CiQueryBuilder::update("users", &fields, "id", CiValue::Integer(1))
                .unwrap()
                .sql,
            "UPDATE users SET name = ? WHERE id = ?"
        );
        assert_eq!(
            CiQueryBuilder::delete("users", "id", CiValue::Integer(1)).sql,
            "DELETE FROM users WHERE id = ?"
        );
    }
}
